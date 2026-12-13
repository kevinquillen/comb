use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Place a real native executable in a disposable package with no PHP on PATH.
fn package() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let source = Path::new(env!("CARGO_BIN_EXE_phpcs"));
    let d = tempfile::tempdir_in(source.parent().unwrap()).unwrap();
    let root = d.path().join("package space");
    fs::create_dir_all(root.join("bin")).unwrap();
    let bin = root
        .join("bin")
        .join(format!("phpcs{}", std::env::consts::EXE_SUFFIX));
    fs::hard_link(source, &bin).unwrap();
    (d, root, bin)
}

/// Value-required options reject bare syntax, while bare report controls are
/// named report selectors. Unknown spellings must fail before a later terminal.
#[test]
fn option_dispatch_spellings_preserve_errors_and_report_fallback_without_php() {
    let (_d, root, bin) = package();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    for token in [
        "--extensions",
        "--stdin-path",
        "--report",
        "--colors=",
        "--runtime-set=",
        "--help=",
        "---version",
    ] {
        let output = Command::new(&bin)
            .args([token, "--version"])
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16), "{token}");
        assert!(output.stdout.is_empty(), "{token}");
        assert_eq!(output.stderr, format!("ERROR: option \"{token}\" not known{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
    }
    for token in ["--report-width", "--report-file", "--report-", "-vvv"] {
        let output = Command::new(&bin)
            .args([token, "--version"])
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{token}");
        assert!(output.stderr.is_empty(), "{token}");
        assert!(output.stdout.starts_with(b"PHP_CodeSniffer version"));
    }
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn native_requests_load_xml_after_validation_without_php_execution() {
    let (_d, root, bin) = package();
    fs::write(root.join("phpcs.xml"), b"malformed XML is deferred").unwrap();
    let output = Command::new(&bin)
        .args(["--parallel=2", "missing.php"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("The file \"missing.php\" does not exist.")
    );
    fs::write(root.join("one.php"), b"INERT").unwrap();
    fs::write(root.join("phpcs.xml"), b"<ruleset/>").unwrap();
    let output = Command::new(&bin)
        .args(["--parallel=2", "one.php"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Native analysis is not implemented"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty());
    assert_eq!(fs::read(root.join("phpcs.xml")).unwrap(), b"<ruleset/>");
}

#[cfg(unix)]
#[test]
fn implicit_stdin_is_captured_before_xml_file_default_validation() {
    use std::io::Write;
    let (_d, root, bin) = package();
    fs::write(
        root.join("phpcs.xml"),
        b"<ruleset><file>missing.php</file></ruleset>",
    )
    .unwrap();
    let mut child = Command::new(&bin)
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"<?php\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(String::from_utf8_lossy(&output.stderr).contains("Native analysis is not implemented"));
    assert!(output.stdout.is_empty());
}

#[cfg(unix)]
#[test]
fn sniff_code_diagnostics_preserve_raw_argument_bytes_before_terminal_requests() {
    use std::os::unix::ffi::OsStringExt;
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .arg(std::ffi::OsString::from_vec(b"--sniffs=Bad\xff".to_vec()))
        .arg("--version")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let problem = b"* Standard codes are not supported: Bad\xff";
    assert_eq!(output.status.code(), Some(16));
    assert!(
        output
            .stderr
            .windows(problem.len())
            .any(|bytes| bytes == problem)
    );
    assert!(output.stdout.is_empty());
}

#[test]
fn config_commands_persist_across_real_processes_without_php() {
    let (_d, root, bin) = package();
    for args in [
        vec!["--config-set", "report_width", "120"],
        vec!["--config-set", "default_standard", "PSR12"],
        vec!["--config-show"],
        vec!["--config-delete", "report_width"],
    ] {
        let output = Command::new(&bin)
            .args(args)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
    }
    let data =
        comb_config::persistent::Data::parse(&fs::read(root.join("CodeSniffer.conf")).unwrap())
            .unwrap();
    assert_eq!(data.get(b"default_standard"), Some(b"PSR12".as_slice()));
    assert_eq!(data.get(b"report_width"), None);
}

#[test]
fn early_exit_and_executable_config_do_not_mutate_files() {
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .args(["--version", "--config-set", "key", "value"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(!root.join("CodeSniffer.conf").exists());
    let source = b"<?php file_put_contents(__DIR__ . '/executed', 'bad');";
    fs::write(root.join("CodeSniffer.conf"), source).unwrap();
    let output = Command::new(&bin)
        .args(["--config-set", "key", "value"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(!root.join("executed").exists());
    assert_eq!(fs::read(root.join("CodeSniffer.conf")).unwrap(), source);
}

#[test]
fn absent_delete_does_not_create_a_file_and_write_failures_are_explicit() {
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .args(["--config-delete", "missing"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(!root.join("CodeSniffer.conf").exists());
    fs::create_dir(root.join("CodeSniffer.conf")).unwrap();
    let output = Command::new(&bin)
        .args(["--config-set", "key", "value"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(root.join("CodeSniffer.conf").is_dir());
}

#[test]
fn oversized_existing_config_is_rejected_before_writing() {
    let (_d, root, bin) = package();
    let source = vec![b' '; 8 * 1024 * 1024 + 1];
    fs::write(root.join("CodeSniffer.conf"), &source).unwrap();
    let output = Command::new(&bin)
        .args(["--config-set", "key", "value"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert_eq!(fs::read(root.join("CodeSniffer.conf")).unwrap(), source);
}

/// Malformed or executable config fails before terminal actions or writes.
/// The error identifies the file without echoing its potentially sensitive bytes.
#[test]
fn invalid_config_errors_identify_the_path_without_exposing_contents() {
    for (name, original) in [
        ("phpcs", env!("CARGO_BIN_EXE_phpcs")),
        ("phpcbf", env!("CARGO_BIN_EXE_phpcbf")),
    ] {
        let (_d, root, _) = package();
        let bin = root
            .join("bin")
            .join(format!("{name}-invalid{}", std::env::consts::EXE_SUFFIX));
        fs::hard_link(original, &bin).unwrap();
        let path = root.join("CodeSniffer.conf");
        for source in [
            b"<?php $phpCodeSnifferConfig = [".as_slice(),
            b"<?php file_put_contents('executed', 'sensitive-value');".as_slice(),
        ] {
            fs::write(&path, source).unwrap();
            for args in [vec!["--version"], vec!["--config-set", "key", "changed"]] {
                let output = Command::new(&bin)
                    .args(args)
                    .current_dir(&root)
                    .env("PATH", &root)
                    .stdin(Stdio::null())
                    .output()
                    .unwrap();
                assert_eq!(output.status.code(), Some(16));
                assert!(output.stdout.is_empty());
                let mut prefix = b"ERROR: Native literal persistent configuration in ".to_vec();
                prefix.extend_from_slice(path.as_os_str().as_encoded_bytes());
                prefix.extend_from_slice(
                    b": unsupported or malformed literal configuration at byte ",
                );
                assert!(output.stderr.starts_with(&prefix), "{:?}", output.stderr);
                assert!(
                    !output
                        .stderr
                        .windows(b"sensitive-value".len())
                        .any(|s| s == b"sensitive-value")
                );
                assert_eq!(fs::read(&path).unwrap(), source);
                assert!(!root.join("executed").exists());
            }
        }
    }
}

/// Actual unreadable files fail before commands and preserve their bytes.
/// This permission acceptance requires an unprivileged Unix process.
#[cfg(unix)]
#[test]
fn unreadable_config_fails_gracefully_before_actions_without_php() {
    use std::os::unix::fs::PermissionsExt;
    for (name, original) in [
        ("phpcs", env!("CARGO_BIN_EXE_phpcs")),
        ("phpcbf", env!("CARGO_BIN_EXE_phpcbf")),
    ] {
        let (_d, root, _) = package();
        let bin = root.join("bin").join(format!("{name}-unreadable"));
        fs::hard_link(original, &bin).unwrap();
        let path = root.join("CodeSniffer.conf");
        let source = b"<?php $phpCodeSnifferConfig = ['key' => 'original'];";
        fs::write(&path, source).unwrap();
        for args in [
            vec!["--help"],
            vec!["--version"],
            vec!["--config-show"],
            vec!["--config-set", "key", "changed"],
            vec!["--config-delete", "key"],
        ] {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
            let denied = fs::File::open(&path).err().map(|e| e.kind());
            let result = Command::new(&bin)
                .args(args)
                .current_dir(&root)
                .env("PATH", &root)
                .stdin(Stdio::null())
                .output();
            let permissions = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(
                denied,
                Some(std::io::ErrorKind::PermissionDenied),
                "permission acceptance requires actual denied reads; run as an unprivileged user"
            );
            assert_eq!(permissions, 0);
            let output = result.unwrap();
            assert_eq!(output.status.code(), Some(16));
            assert!(output.stdout.is_empty());
            let mut expected = b"ERROR: Config file ".to_vec();
            expected.extend_from_slice(path.as_os_str().as_encoded_bytes());
            expected.extend_from_slice(b" is not readable\n\n");
            assert_eq!(output.stderr, expected);
            assert_eq!(fs::read(&path).unwrap(), source);
        }
    }
}

/// Unreadable selected and included XML identifies the failing path without PHP.
/// Actual denied reads are required, and each source remains unchanged.
#[cfg(unix)]
#[test]
fn unreadable_ruleset_errors_identify_selected_and_included_paths() {
    use std::os::unix::fs::PermissionsExt;
    for (name, original) in [
        ("phpcs", env!("CARGO_BIN_EXE_phpcs")),
        ("phpcbf", env!("CARGO_BIN_EXE_phpcbf")),
    ] {
        let (_d, root, _) = package();
        let bin = root.join("bin").join(format!("{name}-unreadable-xml"));
        fs::hard_link(original, &bin).unwrap();
        let path = root.join("unreadable.xml");
        let source = b"<ruleset name='Sensitive configuration'/>";
        fs::write(&path, source).unwrap();
        let canonical = path.canonicalize().unwrap();
        let wrapper = b"<ruleset><rule ref='./unreadable.xml'/></ruleset>";
        fs::write(root.join("wrapper.xml"), wrapper).unwrap();
        for selected in ["unreadable.xml", "wrapper.xml"] {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
            let denied = fs::File::open(&path).err().map(|e| e.kind());
            let plan = comb_config::ruleset::includes::plan(
                &root.join(selected),
                comb_config::ruleset::Mode::Check,
                &root,
                &root,
                None,
            );
            let result = Command::new(&bin)
                .arg(format!("--standard={selected}"))
                .current_dir(&root)
                .env("PATH", &root)
                .stdin(Stdio::null())
                .output();
            let permissions = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
            let error = plan.unwrap_err();
            assert!(matches!(
                &error,
                comb_config::ruleset::includes::Error::Read { path, source }
                    if path == &canonical && source.kind() == std::io::ErrorKind::PermissionDenied
            ));
            assert!(
                std::error::Error::source(&error)
                    .and_then(|source| source.downcast_ref::<std::io::Error>())
                    .is_some_and(|source| source.kind() == std::io::ErrorKind::PermissionDenied)
            );
            assert_eq!(
                denied,
                Some(std::io::ErrorKind::PermissionDenied),
                "permission acceptance requires actual denied reads; run as an unprivileged user"
            );
            assert_eq!(permissions, 0);
            let output = result.unwrap();
            assert_eq!(output.status.code(), Some(16));
            assert!(output.stdout.is_empty());
            let mut prefix = b"ERROR: Cannot read ruleset ".to_vec();
            prefix.extend_from_slice(canonical.as_os_str().as_encoded_bytes());
            prefix.extend_from_slice(b": ");
            assert!(output.stderr.starts_with(&prefix), "{:?}", output.stderr);
            assert!(
                output
                    .stderr
                    .windows(b"Permission denied".len())
                    .any(|s| s == b"Permission denied")
            );
            assert!(
                !output
                    .stderr
                    .windows(b"Sensitive configuration".len())
                    .any(|s| s == b"Sensitive configuration")
            );
            assert_eq!(fs::read(&path).unwrap(), source);
            assert_eq!(fs::read(root.join("wrapper.xml")).unwrap(), wrapper);
        }
    }
}

/// Inaccessible config targets are explicit failures, not absent/default config.
#[cfg(unix)]
#[test]
fn inaccessible_config_parent_fails_without_ignoring_or_replacing_the_link() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    for (name, original) in [
        ("phpcs", env!("CARGO_BIN_EXE_phpcs")),
        ("phpcbf", env!("CARGO_BIN_EXE_phpcbf")),
    ] {
        let (_d, root, _) = package();
        let bin = root.join("bin").join(format!("{name}-parent"));
        fs::hard_link(original, &bin).unwrap();
        let directory = root.join("locked");
        fs::create_dir(&directory).unwrap();
        let source = b"<?php $phpCodeSnifferConfig = ['key' => 'original'];";
        fs::write(directory.join("data.conf"), source).unwrap();
        let path = root.join("CodeSniffer.conf");
        symlink("locked/data.conf", &path).unwrap();
        for args in [vec!["--version"], vec!["--config-set", "key", "changed"]] {
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).unwrap();
            let denied = fs::metadata(&path).err().map(|e| e.kind());
            let result = Command::new(&bin)
                .args(args)
                .current_dir(&root)
                .env("PATH", &root)
                .stdin(Stdio::null())
                .output();
            let permissions = fs::metadata(&directory).unwrap().permissions().mode() & 0o777;
            fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
            assert_eq!(
                denied,
                Some(std::io::ErrorKind::PermissionDenied),
                "permission acceptance requires actual denied metadata; run unprivileged"
            );
            assert_eq!(permissions, 0);
            let output = result.unwrap();
            assert_eq!(output.status.code(), Some(16));
            assert!(output.stdout.is_empty());
            let mut expected = b"ERROR: Config file ".to_vec();
            expected.extend_from_slice(path.as_os_str().as_encoded_bytes());
            expected.extend_from_slice(b" is not readable\n\n");
            assert_eq!(output.stderr, expected);
            assert_eq!(fs::read_link(&path).unwrap(), Path::new("locked/data.conf"));
            assert_eq!(fs::read(directory.join("data.conf")).unwrap(), source);
        }
    }
}

/// Failed default/configured catalog reads identify the root and preserve I/O causes.
#[cfg(unix)]
#[test]
fn inaccessible_catalog_errors_identify_the_root_without_partial_listings() {
    use std::os::unix::fs::PermissionsExt;
    for (name, original) in [
        ("phpcs", env!("CARGO_BIN_EXE_phpcs")),
        ("phpcbf", env!("CARGO_BIN_EXE_phpcbf")),
    ] {
        for relative in ["src/Standards", "extra", "xml-extra"] {
            let (_d, root, _) = package();
            let root = root.canonicalize().unwrap();
            let bin = root.join("bin").join(format!("{name}-catalog"));
            fs::hard_link(original, &bin).unwrap();
            let directory = root.join(if relative == "xml-extra" {
                "extra"
            } else {
                relative
            });
            fs::create_dir_all(&directory).unwrap();
            let config = if relative == "extra" {
                let mut data = comb_config::persistent::Data::default();
                data.set(b"installed_paths", Some(b"./extra")).unwrap();
                let bytes = data.encode().unwrap();
                fs::write(root.join("CodeSniffer.conf"), &bytes).unwrap();
                Some(bytes)
            } else {
                None
            };
            let xml = if relative == "xml-extra" {
                let bytes = b"<ruleset><config name='installed_paths' value='./extra'/><arg name='standard' value='Missing'/></ruleset>";
                fs::write(root.join("ruleset.xml"), bytes).unwrap();
                Some(bytes.as_slice())
            } else {
                None
            };
            let flags: &[&str] = if xml.is_some() {
                &["--standard=ruleset.xml"]
            } else {
                &["-i", "--version"]
            };
            for flag in flags {
                fs::set_permissions(&directory, fs::Permissions::from_mode(0o000)).unwrap();
                let denied = fs::read_dir(&directory).err().map(|e| e.kind());
                let names = comb_config::ruleset::standards::installed_names(
                    std::slice::from_ref(&directory),
                    false,
                );
                let result = Command::new(&bin)
                    .arg(flag)
                    .current_dir(&root)
                    .env("PATH", &root)
                    .stdin(Stdio::null())
                    .output();
                let permissions = fs::metadata(&directory).unwrap().permissions().mode() & 0o777;
                fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
                assert_eq!(
                    denied,
                    Some(std::io::ErrorKind::PermissionDenied),
                    "permission acceptance requires actual denied directory reads; run unprivileged"
                );
                assert_eq!(permissions, 0);
                let error = names.unwrap_err();
                assert!(std::error::Error::source(&error)
                    .and_then(|source| source.downcast_ref::<std::io::Error>())
                    .is_some_and(|source| source.kind() == std::io::ErrorKind::PermissionDenied));
                let output = result.unwrap();
                assert_eq!(output.status.code(), Some(16));
                assert!(output.stdout.is_empty());
                let mut prefix = b"ERROR: Cannot enumerate installed-standard directory ".to_vec();
                prefix.extend_from_slice(directory.as_os_str().as_encoded_bytes());
                prefix.extend_from_slice(b": ");
                assert!(output.stderr.starts_with(&prefix), "{:?}", output.stderr);
                assert!(
                    output
                        .stderr
                        .windows(b"Permission denied".len())
                        .any(|s| s == b"Permission denied")
                );
                assert_eq!(fs::read_dir(&directory).unwrap().count(), 0);
                assert_eq!(root.join("CodeSniffer.conf").is_file(), config.is_some());
                if let Some(bytes) = &config {
                    assert_eq!(fs::read(root.join("CodeSniffer.conf")).unwrap(), *bytes);
                }
                if let Some(bytes) = xml {
                    assert_eq!(fs::read(root.join("ruleset.xml")).unwrap(), bytes);
                }
            }
        }
    }
}

/// Permission failures preserve exact diagnostics and bytes; runtime protection
/// avoids the write altogether. Root-like filesystems may still permit writes.
#[cfg(unix)]
#[test]
fn read_only_config_write_diagnostics_and_runtime_protection_without_php() {
    use std::os::unix::fs::PermissionsExt;
    let (_d, root, bin) = package();
    let path = root.join("CodeSniffer.conf");
    let mut data = comb_config::persistent::Data::default();
    data.set(b"key", Some(b"original")).unwrap();
    let source = data.encode().unwrap();
    fs::write(&path, &source).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o444)).unwrap();
    let writable = fs::OpenOptions::new().write(true).open(&path).is_ok();
    for args in [
        vec![
            "--runtime-set",
            "key",
            "temporary",
            "--config-set",
            "key",
            "changed",
        ],
        vec![
            "--runtime-set",
            "key",
            "temporary",
            "--config-delete",
            "key",
        ],
    ] {
        let output = Command::new(&bin)
            .args(args)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert!(output.stderr.is_empty());
        assert_eq!(fs::read(&path).unwrap(), source);
    }
    for args in [
        ["--config-set", "key", "changed"].as_slice(),
        ["--config-delete", "key"].as_slice(),
    ] {
        let output = Command::new(&bin)
            .args(args)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(if writable { 0 } else { 16 }));
        if writable {
            assert!(output.stderr.is_empty());
        } else {
            assert!(output.stdout.is_empty());
            let mut expected = b"ERROR: Config file ".to_vec();
            expected.extend_from_slice(path.as_os_str().as_encoded_bytes());
            expected.extend_from_slice(b" is not writable\n\n\n");
            assert_eq!(output.stderr, expected);
            assert_eq!(fs::read(&path).unwrap(), source);
        }
    }
}

#[test]
fn stored_presentation_is_used_by_help_and_cli_can_override_it() {
    let (_d, root, bin) = package();
    let mut data = comb_config::persistent::Data::default();
    data.set(b"colors", Some(b"1")).unwrap();
    data.set(b"report_width", Some(b"60")).unwrap();
    fs::write(root.join("CodeSniffer.conf"), data.encode().unwrap()).unwrap();
    for (args, expected) in [
        (
            vec!["--help"],
            vec![
                b"--colors".to_vec(),
                b"--report-width=60".to_vec(),
                b"--help".to_vec(),
            ],
        ),
        (
            vec!["--no-colors", "--report-width=80", "--help"],
            vec![
                b"--no-colors".to_vec(),
                b"--report-width=80".to_vec(),
                b"--help".to_vec(),
            ],
        ),
    ] {
        let output = Command::new(&bin)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert_eq!(
            output.stdout,
            comb_cli::execute(comb_cli::Command::Phpcs, &expected, 80)
                .unwrap()
                .stdout
        );
    }
}

#[test]
fn runtime_values_are_first_wins_and_persist_only_when_an_unprotected_key_is_written() {
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .args([
            "--runtime-set",
            "key",
            "first",
            "--runtime-set",
            "key",
            "second",
            "--config-set",
            "key",
            "third",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("old value was \"first\""));
    assert!(!root.join("CodeSniffer.conf").exists());
    let output = Command::new(&bin)
        .args([
            "--runtime-set",
            "key",
            "first",
            "--config-set",
            "other",
            "value",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    let data =
        comb_config::persistent::Data::parse(&fs::read(root.join("CodeSniffer.conf")).unwrap())
            .unwrap();
    assert_eq!(data.get(b"key"), Some(b"first".as_slice()));
    assert_eq!(data.get(b"other"), Some(b"value".as_slice()));
}

#[test]
fn selection_options_can_precede_information_and_config_commands() {
    let (_d, root, bin) = package();
    for args in [
        vec![
            "--standard=Unknown,psr12",
            "--encoding=UTF-8",
            "--report=json",
            "--version",
        ],
        vec![
            "--standard=",
            "--report=PERFORMANCE",
            "--config-set",
            "key",
            "value",
        ],
    ] {
        let output = Command::new(&bin)
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
    }
    assert!(root.join("CodeSniffer.conf").is_file());
}

#[cfg(unix)]
#[test]
fn basepath_errors_preserve_raw_bytes_before_terminal_requests_without_php() {
    use std::os::unix::ffi::OsStringExt;
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .arg(std::ffi::OsString::from_vec(
            b"--basepath=missing\xff".to_vec(),
        ))
        .arg("--version")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    let problem = b"The specified basepath \"missing\xff\" points to a non-existent directory";
    assert!(
        output
            .stderr
            .windows(problem.len())
            .any(|bytes| bytes == problem)
    );
    assert!(output.stdout.is_empty());
}

#[cfg(unix)]
#[test]
fn report_path_diagnostics_preserve_raw_argument_bytes_without_php() {
    use std::os::unix::ffi::OsStringExt;
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .arg(std::ffi::OsString::from_vec(
            b"--report-json=missing\xff/out.txt".to_vec(),
        ))
        .arg("--version")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    let problem=b"The specified json report file path \"missing\xff/out.txt\" points to a non-existent directory";
    assert!(
        output
            .stderr
            .windows(problem.len())
            .any(|part| part == problem)
    );
    assert!(output.stdout.is_empty());
}

#[test]
fn modeled_prefix_settings_reach_version_without_php() {
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .args(["--parallel=2", "--cache", "-vqm", "--version"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    assert!(output.stdout.starts_with(b"PHP_CodeSniffer version"));
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn earlier_prefix_validation_errors_prevent_config_writes() {
    let (_d, root, bin) = package();
    for (prefix, expected) in [
        (
            "missing.php",
            b"The file \"missing.php\" does not exist.".as_slice(),
        ),
        ("-qz", b"option \"-z\" not known"),
        ("--extensions=inc/JS", b"Received: inc/JS"),
    ] {
        let output = Command::new(&bin)
            .args([prefix, "--config-set", "key", "value"])
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16));
        assert!(
            output.stderr.windows(expected.len()).any(|p| p == expected),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!root.join("CodeSniffer.conf").exists());
    }
}

#[test]
fn clustered_help_preserves_reached_presentation_and_ignores_suffixes() {
    let (_d, root, bin) = package();
    let run = |args: &[&str]| {
        Command::new(&bin)
            .args(args)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let expected = run(&["--report-width=60", "--help"]);
    let actual = run(&[
        "--report-width=60",
        "--parallel=2",
        "-pqh-z",
        "--config-set",
        "key",
        "value",
    ]);
    assert_eq!(actual.status.code(), Some(0));
    assert_eq!(actual.stdout, expected.stdout);
    assert_eq!(actual.stderr, expected.stderr);
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn installed_listing_uses_metadata_and_runtime_paths_without_php() {
    let (_d, root, bin) = package();
    for name in ["Beta10", "Beta2", "Generic"] {
        let directory = root.join("src/Standards").join(name);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("ruleset.xml"), b"not XML and never parsed").unwrap();
    }
    fs::create_dir_all(root.join("extra/Zulu")).unwrap();
    fs::write(root.join("extra/Zulu/ruleset.xml"), b"inert").unwrap();
    let output = Command::new(&bin)
        .args([
            "--runtime-set",
            "installed_paths",
            "./extra",
            "-vi",
            "--config-set",
            "key",
            "value",
        ])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(
        output.stdout,
        format!("The installed coding standards are Beta2, Beta10 and Zulu{eol}").as_bytes()
    );
    assert!(output.stderr.is_empty());
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn empty_installed_listing_and_earlier_errors_have_distinct_exit_codes() {
    let (_d, root, bin) = package();
    let run = |args: &[&str]| {
        Command::new(&bin)
            .args(args)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    };
    let empty = run(&["-i"]);
    assert_eq!(empty.status.code(), Some(0));
    assert!(
        empty
            .stdout
            .starts_with(b"No coding standards are installed.")
    );
    let failure = run(&["missing.php", "-i"]);
    assert_eq!(failure.status.code(), Some(16));
    assert!(failure.stdout.is_empty());
}

#[cfg(unix)]
#[test]
fn invalid_generator_diagnostics_preserve_raw_bytes_without_php() {
    use std::os::unix::ffi::OsStringExt;
    let (_d, root, bin) = package();
    let output = Command::new(&bin)
        .arg(std::ffi::OsString::from_vec(
            b"--generator=Bad\xff".to_vec(),
        ))
        .args(["--config-set", "key", "value"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    let problem=b"\"Bad\xff\" is not a valid generator. The following generators are supported: Text, HTML and Markdown.";
    assert!(
        output
            .stderr
            .windows(problem.len())
            .any(|part| part == problem)
    );
    assert!(output.stdout.is_empty());
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn action_flags_precede_terminal_requests_without_executing_actions() {
    let (_d, root, bin) = package();
    fs::write(
        root.join("phpcs.xml"),
        b"not XML and not loaded for terminal requests",
    )
    .unwrap();
    let output = Command::new(&bin)
        .args(["-qae", "--version"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.starts_with(b"PHP_CodeSniffer version"));
    assert!(output.stderr.is_empty());
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn unfinished_native_action_requests_fail_without_processing_xml() {
    let (_d, root, bin) = package();
    fs::write(root.join("phpcs.xml"), b"not XML").unwrap();
    for (flag, message) in [
        (
            "-a",
            b"Native interactive checking is not implemented".as_slice(),
        ),
        ("-e", b"Native ruleset explanation is not implemented"),
    ] {
        let output = Command::new(&bin)
            .arg(flag)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16));
        assert!(output.stdout.is_empty());
        assert!(
            output
                .stderr
                .windows(message.len())
                .any(|part| part == message)
        );
    }
}

#[test]
fn filter_selection_precedes_terminal_requests_without_loading_classes() {
    let (_d, root, bin) = package();
    fs::write(root.join("phpcs.xml"), b"not XML").unwrap();
    let output = Command::new(&bin)
        .args(["--filter=./missing/Custom.php", "--version"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.starts_with(b"PHP_CodeSniffer version"));
    assert!(output.stderr.is_empty());
    assert!(!root.join("CodeSniffer.conf").exists());
}

#[test]
fn native_filter_execution_fails_before_constructor_input_or_xml() {
    let (_d, root, bin) = package();
    fs::write(root.join("phpcs.xml"), b"not XML").unwrap();
    for value in ["--filter=GitModified", "--filter="] {
        let output = Command::new(&bin)
            .arg(value)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16));
        assert!(output.stdout.is_empty());
        let message = b"Native file filtering is not implemented";
        assert!(
            output
                .stderr
                .windows(message.len())
                .any(|part| part == message)
        );
    }
}

#[test]
fn bootstrap_metadata_before_version_never_executes_php() {
    let (_d, root, bin) = package();
    fs::write(
        root.join("boot.php"),
        b"<?php file_put_contents(__DIR__ . '/executed', 'bad');",
    )
    .unwrap();
    fs::write(root.join("phpcs.xml"), b"not XML").unwrap();
    let output = Command::new(&bin)
        .args(["--bootstrap=boot.php", "--version"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.starts_with(b"PHP_CodeSniffer version"));
    assert!(!root.join("executed").exists());
}

#[test]
fn native_bootstrap_execution_fails_before_constructor_input_or_xml() {
    let (_d, root, bin) = package();
    fs::write(root.join("boot.php"), b"inert").unwrap();
    fs::write(root.join("phpcs.xml"), b"not XML").unwrap();
    let output = Command::new(&bin)
        .arg("--bootstrap=boot.php")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    let message = b"Native bootstrap execution is not implemented";
    assert!(output.stderr.windows(message.len()).any(|p| p == message));
}

/// Reached terminal actions must neither read an open stdin pipe nor parse XML.
/// Flag-like runtime values belong to their assignment, not to the action scanner.
#[test]
fn terminal_actions_preserve_parameter_ownership_without_constructor_io() {
    use std::time::{Duration, Instant};
    let cases: &[&[&str]] = &[
        &["--runtime-set", "-i", "-h", "--version"],
        &[
            "--runtime-set",
            "-a",
            "--bootstrap=missing.php",
            "--version",
        ],
        &["--runtime-set", "--bogus", "-z", "--version"],
        &["--runtime-set", "-", "missing.php", "--version"],
        &["--runtime-set", "", "", "--version"],
        &[
            "-",
            "--runtime-set",
            "--help",
            "-i",
            "missing.php",
            "--version",
        ],
    ];
    for source in [env!("CARGO_BIN_EXE_phpcs"), env!("CARGO_BIN_EXE_phpcbf")] {
        let d = tempfile::tempdir_in(Path::new(source).parent().unwrap()).unwrap();
        let root = d.path().join("package space");
        fs::create_dir_all(root.join("bin")).unwrap();
        let bin = root
            .join("bin")
            .join(Path::new(source).file_name().unwrap());
        fs::hard_link(source, &bin).unwrap();
        fs::write(root.join("phpcs.xml"), b"malformed XML must remain unread").unwrap();
        for args in cases {
            let mut child = Command::new(&bin)
                .args(*args)
                .current_dir(&root)
                .env("PATH", &root)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let input = child.stdin.take().unwrap();
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                if child.try_wait().unwrap().is_some() {
                    break;
                }
                if Instant::now() >= deadline {
                    child.kill().unwrap();
                    child.wait().unwrap();
                    panic!("terminal request waited for constructor input: {args:?}");
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let output = child.wait_with_output().unwrap();
            drop(input);
            assert_eq!(output.status.code(), Some(0), "{args:?}: {output:?}");
            assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
            assert_eq!(
                output.stdout,
                format!(
                    "PHP_CodeSniffer version 4.0.4 (stable) by Squiz and PHPCSStandards{}",
                    if cfg!(windows) { "\r\n" } else { "\n" }
                )
                .as_bytes(),
                "{args:?}"
            );
            assert!(!root.join("CodeSniffer.conf").exists());
            assert_eq!(
                fs::read(root.join("phpcs.xml")).unwrap(),
                b"malformed XML must remain unread"
            );
        }
    }
}

/// Missing selected standards use Runner's diagnostic before any XML is loaded.
#[test]
fn missing_standard_diagnostics_list_catalog_without_usage_or_lossy_bytes() {
    let (_d, root, bin) = package();
    fs::create_dir_all(root.join("src/Standards/Fixture")).unwrap();
    fs::write(root.join("src/Standards/Fixture/ruleset.xml"), b"not XML").unwrap();
    let output = Command::new(&bin)
        .arg("--standard=src/Standards/Fixture/ruleset.xml,Missing")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    let end = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(output.stderr, format!("ERROR: the \"Missing\" coding standard is not installed.{end}{end}The only coding standard installed is Fixture{end}").as_bytes());
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let output = Command::new(&bin)
            .arg(std::ffi::OsString::from_vec(
                b"--standard=Missing\xff".to_vec(),
            ))
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16));
        assert!(output.stdout.is_empty());
        assert_eq!(output.stderr,b"ERROR: the \"Missing\xff\" coding standard is not installed.\n\nThe only coding standard installed is Fixture\n");
    }
}

/// XML failures retain upstream positions and raw ruleset paths without PHP.
#[test]
fn document_start_xml_errors_match_positions_without_php_execution() {
    let (_d, root, bin) = package();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    for (source, line, column, detail) in [
        ("", 1, 1, "Document is empty"),
        ("\r\n\ttext", 2, 2, "Start tag expected, '<' not found"),
        (
            "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"1\" n:a=\"2\" b=no/></ruleset>",
            1,
            70,
            "AttValue: \" or ' expected\n- On line 1, column 70: attributes construct error\n- On line 1, column 70: Namespaced Attribute a in 'urn:m' redefined\n- On line 1, column 70: Couldn't find end of Start Tag custom line 1",
        ),
        (
            "<m:ruleset xmlns:m=\"urn:m\" name=no/>",
            1,
            33,
            "AttValue: \" or ' expected\n- On line 1, column 33: attributes construct error\n- On line 1, column 33: Couldn't find end of Start Tag ruleset line 1",
        ),
        (
            "<ruleset xmlns:m=\"urn:m\"><m:custom a=no/></ruleset>",
            1,
            38,
            "AttValue: \" or ' expected\n- On line 1, column 38: attributes construct error\n- On line 1, column 38: Couldn't find end of Start Tag custom line 1",
        ),
        (
            "<ruleset xmlns:m=\"http://example.invalid/schema\"><m:rule></m:arg></ruleset>",
            1,
            66,
            "Opening and ending tag mismatch: rule line 1 and arg",
        ),
        (
            "<ruleset xmlns:m=\"urn:m\"><m:rule></m:arg></ruleset>",
            1,
            42,
            "Opening and ending tag mismatch: rule line 1 and arg",
        ),
        (
            "<ruleset xmlns:规则=\"urn:m\"><规则:名称></规则:属性></ruleset>",
            1,
            42,
            "Opening and ending tag mismatch: 名称 line 1 and 属性",
        ),
    ] {
        let path = root.join("café.xml");
        fs::write(&path, source).unwrap();
        let output = Command::new(&bin)
            .arg("--standard=café.xml")
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16));
        assert!(output.stdout.is_empty());
        let mut expected = b"ERROR: Ruleset ".to_vec();
        expected.extend_from_slice(path.canonicalize().unwrap().as_os_str().as_encoded_bytes());
        expected.extend_from_slice(format!(" is not valid{eol}- On line {line}, column {column}: {detail}{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
        assert_eq!(output.stderr, expected);
        assert_eq!(fs::read(path).unwrap(), source.as_bytes());
        assert!(!root.join("CodeSniffer.conf").exists());
    }
}

/// Successful-document warnings do not leak into an included XML failure without PHP.
#[test]
fn included_xml_errors_do_not_retain_parent_namespace_warnings() {
    let (_d, root, bin) = package();
    let parent = br#"<ruleset xmlns:m="urn:m" xmlns:n="urn:m" m:parent="1" n:parent="2"><rule ref="./inputs/error.xml"/></ruleset>"#;
    let child = b"<ruleset><rule></arg></ruleset>";
    fs::create_dir_all(root.join("inputs")).unwrap();
    fs::write(root.join("warning.xml"), parent).unwrap();
    let path = root.join("inputs/error.xml");
    fs::write(&path, child).unwrap();
    let output = Command::new(&bin)
        .arg("--standard=warning.xml")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    let mut expected = b"ERROR: Ruleset ".to_vec();
    expected.extend_from_slice(path.canonicalize().unwrap().as_os_str().as_encoded_bytes());
    expected.extend_from_slice(format!(" is not valid{eol}- On line 1, column 22: Opening and ending tag mismatch: rule line 1 and arg{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, expected);
    assert_eq!(fs::read(root.join("warning.xml")).unwrap(), parent);
    assert_eq!(fs::read(path).unwrap(), child);
    assert!(!root.join("CodeSniffer.conf").exists());
}

/// Relative namespace warnings keep exact fatal CLI output without PHP on PATH.
#[test]
fn native_relative_namespace_warning_precedes_fatal_xml_error() {
    let (_d, root, bin) = package();
    let source = br#"<ruleset xmlns="relative"><rule></arg></ruleset>"#;
    let path = root.join("relative.xml");
    fs::write(&path, source).unwrap();
    let output = Command::new(&bin)
        .arg("--standard=relative.xml")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    let mut expected = b"ERROR: Ruleset ".to_vec();
    expected.extend_from_slice(path.canonicalize().unwrap().as_os_str().as_encoded_bytes());
    expected.extend_from_slice(format!(" is not valid{eol}- On line 1, column 26: xmlns: URI relative is not absolute\n- On line 1, column 39: Opening and ending tag mismatch: rule line 1 and arg{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, expected);
    assert_eq!(fs::read(path).unwrap(), source);
    assert!(!root.join("CodeSniffer.conf").exists());
}

/// Namespace metadata reaches startup without executing or resolving schema bytes.
#[test]
fn native_namespace_rulesets_load_without_schema_or_php_execution() {
    let (_d, root, bin) = package();
    let sentinel = b"<?php file_put_contents('namespace-ran', 'unexpected');\n";
    fs::write(root.join("sentinel.php"), sentinel).unwrap();
    for source in [
        br#"<ruleset xmlns="relative"/>"#.as_slice(),
        br#"<ruleset xmlns:m="../rules"><m:autoload>sentinel.php</m:autoload></ruleset>"#,
        br#"<m:ruleset xmlns:m="urn:metadata"><m:autoload>sentinel.php</m:autoload><m:arg name="bootstrap" value="sentinel.php"/><m:ini name="unknown" value="invalid"/><m:custom arbitrary="x"><autoload>sentinel.php</autoload><rule ref="Missing"/></m:custom><arg name="parallel" value="2"><m:custom/></arg></m:ruleset>"#.as_slice(),
        br#"<ruleset xmlns:m="urn:metadata" xmlns:s="http://www.w3.org/2001/XMLSchema-instance" s:noNamespaceSchemaLocation="sentinel.php"><arg name="parallel" value="2" m:value="invalid"/><rule m:ref="Missing.Sniff.Rule"/></ruleset>"#.as_slice(),
        br#"<ruleset xmlns:xsi="urn:metadata" xsi:noNamespaceSchemaLocation="sentinel.php"><arg name="parallel" value="2" xsi:value="invalid"/><rule xsi:ref="Missing.Sniff.Rule"/></ruleset>"#,
        "<ruleset xmlns:规则=\"urn:metadata\" 规则:noNamespaceSchemaLocation=\"sentinel.php\"><arg name=\"parallel\" value=\"2\" 规则:value=\"invalid\"/><rule 规则:ref=\"Missing.Sniff.Rule\"/></ruleset>".as_bytes(),
    ] {
        fs::write(root.join("namespace.xml"), source).unwrap();
        let output = Command::new(&bin)
            .arg("--standard=namespace.xml")
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16));
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("Native analysis is not implemented"),
            "{output:?}"
        );
        assert!(!root.join("namespace-ran").exists());
        assert_eq!(fs::read(root.join("namespace.xml")).unwrap(), source);
        assert_eq!(fs::read(root.join("sentinel.php")).unwrap(), sentinel);
        assert!(!root.join("CodeSniffer.conf").exists());
    }
}

/// Retained bundled metadata lists real standard names with no PHP on PATH.
#[test]
fn native_retained_catalog_lists_standard_names_without_php() {
    let (_d, root, bin) = package();
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/standards");
    for name in ["Generic", "PEAR", "PSR1", "PSR12", "PSR2", "Squiz", "Zend"] {
        let directory = root.join("src/Standards").join(name);
        fs::create_dir_all(&directory).unwrap();
        fs::copy(
            data.join(name).join("ruleset.xml"),
            directory.join("ruleset.xml"),
        )
        .unwrap();
    }
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    for args in [vec!["-i"], vec!["--standard=psr12", "-i"]] {
        let output = Command::new(&bin)
            .args(args)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        assert!(output.stderr.is_empty());
        assert_eq!(
            output.stdout,
            format!(
                "The installed coding standards are PEAR, PSR1, PSR2, PSR12, Squiz and Zend{eol}"
            )
            .as_bytes()
        );
    }
    assert!(!root.join("CodeSniffer.conf").exists());
}

/// Missing references remain ordered blocking startup errors without PHP execution.
#[test]
fn missing_reference_errors_are_aggregated_before_the_no_sniffs_error() {
    let (_d, root, bin) = package();
    let source =
        br#"<ruleset><rule ref="Missing.One.Sniff"/><rule ref="Missing.Two.Sniff"/></ruleset>"#;
    fs::write(root.join("missing.xml"), source).unwrap();
    let output = Command::new(&bin)
        .arg("--standard=missing.xml")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, format!("ERROR: Referenced sniff \"Missing.One.Sniff\" does not exist.{eol}ERROR: Referenced sniff \"Missing.Two.Sniff\" does not exist.{eol}ERROR: No sniffs were registered.{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
    assert_eq!(fs::read(root.join("missing.xml")).unwrap(), source);
    assert!(!root.join("CodeSniffer.conf").exists());
}

/// Rule-setting errors remain ordered alongside a missing reference and final count.
#[test]
fn cached_message_type_errors_do_not_hide_prior_missing_references() {
    let (_d, root, bin) = package();
    let source = br#"<ruleset><rule ref="Missing.One.Sniff"><type>invalid</type></rule></ruleset>"#;
    fs::write(root.join("mixed.xml"), source).unwrap();
    let output = Command::new(&bin)
        .arg("--standard=mixed.xml")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, format!("ERROR: Referenced sniff \"Missing.One.Sniff\" does not exist.{eol}ERROR: Message type \"invalid\" for \"Missing.One.Sniff\" is invalid; must be \"error\" or \"warning\".{eol}ERROR: No sniffs were registered.{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
    assert_eq!(fs::read(root.join("mixed.xml")).unwrap(), source);
    assert!(!root.join("CodeSniffer.conf").exists());
}

/// A multiline cached property error uses native platform separators without PHP.
#[test]
fn cached_legacy_array_cli_error_has_one_prefix_and_platform_line_endings() {
    let (_d, root, bin) = package();
    let source = br#"<ruleset><rule ref="Internal.NoCodeFound"><properties><property name="a" type="array" value="one,two"/></properties></rule></ruleset>"#;
    fs::write(root.join("legacy.xml"), source).unwrap();
    let output = Command::new(&bin)
        .arg("--standard=legacy.xml")
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert_eq!(output.stderr, format!("ERROR: Passing an array of values to a property using a comma-separated string{eol}is no longer supported since PHP_CodeSniffer 4.0.0.{eol}The unsupported syntax was used for property \"a\"{eol}for sniff \"Internal.NoCodeFound\".{eol}Pass array values via <element [key=\"...\" ]value=\"...\"> nodes instead.{eol}ERROR: No sniffs were registered.{eol}{eol}Run \"phpcs --help\" for usage information{eol}{eol}").as_bytes());
    assert_eq!(fs::read(root.join("legacy.xml")).unwrap(), source);
    assert!(!root.join("CodeSniffer.conf").exists());
}
