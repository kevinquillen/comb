#![cfg(unix)]
use comb_config::ruleset::settings::{Settings, StdinError};
use std::{io::Write, os::unix::net::UnixStream};

#[test]
fn meaningful_bytes_are_preserved_and_implicit_input_skips_later_paths() {
    let (input, mut writer) = UnixStream::pair().unwrap();
    let bytes = b" \0<?php\r\n\xff\0 \n";
    writer.write_all(bytes).unwrap();
    drop(writer);
    let initial = Settings::default();
    let state = initial.read_nonterminal_stdin(input).unwrap();
    assert!(state.stdin);
    assert_eq!(state.stdin_content.as_deref(), Some(bytes.as_slice()));
    assert!(!initial.stdin);
    let d = tempfile::tempdir().unwrap();
    assert_eq!(
        state.apply(&[b"missing.php".to_vec()], d.path()).unwrap(),
        state
    );
}

#[test]
fn empty_whitespace_and_idle_input_preserve_explicit_request_state() {
    let d = tempfile::tempdir().unwrap();
    for bytes in [b"".as_slice(), b" \t\n\r\x0b\0"] {
        let (input, mut writer) = UnixStream::pair().unwrap();
        writer.write_all(bytes).unwrap();
        drop(writer);
        let initial = Settings::default()
            .apply(&[b"-".to_vec()], d.path())
            .unwrap();
        assert_eq!(initial.read_nonterminal_stdin(input).unwrap(), initial);
    }
    let (input, _writer) = UnixStream::pair().unwrap();
    assert_eq!(
        Settings::default().read_nonterminal_stdin(input).unwrap(),
        Settings::default()
    );
}

#[test]
fn ready_lines_are_kept_when_a_later_readiness_wait_times_out() {
    let (input, mut writer) = UnixStream::pair().unwrap();
    writer.write_all(b"<?php\nsecond\n").unwrap();
    let state = Settings::default().read_nonterminal_stdin(input).unwrap();
    assert_eq!(
        state.stdin_content.as_deref(),
        Some(b"<?php\nsecond\n".as_slice())
    );
}

#[test]
fn read_errors_and_limits_do_not_return_partial_state() {
    let d = tempfile::tempdir().unwrap();
    let initial = Settings::default();
    assert!(matches!(
        initial.read_nonterminal_stdin(std::fs::File::open(d.path()).unwrap()),
        Err(StdinError::Io(_))
    ));
    let path = d.path().join("large");
    std::fs::write(&path, vec![b'x'; 8 * 1024 * 1024 + 1]).unwrap();
    assert!(matches!(
        initial.read_nonterminal_stdin(std::fs::File::open(path).unwrap()),
        Err(StdinError::Limit)
    ));
    assert_eq!(initial, Settings::default());
}

#[test]
fn null_device_eof_preserves_implicit_and_explicit_request_state() {
    let d = tempfile::tempdir().unwrap();
    let explicit = Settings::default()
        .apply(&[b"-".to_vec()], d.path())
        .unwrap();
    for initial in [Settings::default(), explicit] {
        let state = initial
            .read_nonterminal_stdin(std::fs::File::open("/dev/null").unwrap())
            .expect("null-device stdin must reach EOF without a descriptor error");
        assert_eq!(state, initial);
    }
}
