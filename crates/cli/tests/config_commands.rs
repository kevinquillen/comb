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
