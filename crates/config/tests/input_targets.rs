use comb_config::ruleset::settings::Settings;
use std::fs;

#[test]
fn positional_targets_keep_duplicates_and_stdin_only_stops_later_paths() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    let state = Settings::default()
        .apply(
            &[
                b"one.php".to_vec(),
                b"one.php".to_vec(),
                b"-".to_vec(),
                b"missing.php".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(
        state.files,
        vec![d.path().join("one.php").canonicalize().unwrap(); 2]
    );
    assert!(state.stdin);
    assert_eq!(fs::read(d.path().join("one.php")).unwrap(), b"INERT");
}

#[test]
fn list_entries_use_batch_cwd_and_stdin_path_fallback_is_trimmed_without_retry() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("lists")).unwrap();
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    fs::write(
        d.path().join("lists/input.txt"),
        b"\r\n one.php \r\none.php\n",
    )
    .unwrap();
    let state = Settings::default()
        .apply(
            &[
                b"--file-list=lists/input.txt".to_vec(),
                b"--stdin-path= one.php ".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(
        state.files,
        vec![d.path().join("one.php").canonicalize().unwrap(); 2]
    );
    assert_eq!(state.stdin_path, Some("one.php".into()));
    assert!(!state.stdin);
}

#[test]
fn failed_input_batches_leave_the_receiver_unchanged_and_reject_special_lists() {
    use comb_config::ruleset::settings::Error;
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    let state = Settings::default();
    assert!(matches!(
        state.apply(&[b"one.php".to_vec(), b"missing.php".to_vec()], d.path()),
        Err(Error::MissingInput(_))
    ));
    assert!(matches!(
        state.apply(&[b"--file-list=missing.txt".to_vec()], d.path()),
        Err(Error::MissingFileList(_))
    ));
    assert!(matches!(
        state.apply(&[b"--file-list=.".to_vec()], d.path()),
        Err(Error::FileListRead(_))
    ));
    for value in [
        b"--file-list=~/input.txt".as_slice(),
        b"--stdin-path=phar://source",
        b"--file-list=/dev/fd/0",
        b"bad\0path",
    ] {
        assert!(matches!(
            state.apply(&[value.to_vec()], d.path()),
            Err(Error::Unsupported(_))
        ));
    }
    assert_eq!(state, Settings::default());
    let protected = state
        .apply(&[b"--stdin-path=first".to_vec()], d.path())
        .unwrap();
    let unchanged = protected
        .apply(&[b"--stdin-path=phar://ignored".to_vec()], d.path())
        .unwrap();
    assert_eq!(protected, unchanged);
    assert!(
        state
            .apply(&[b"-".to_vec(), b"ignored\0path".to_vec()], d.path())
            .unwrap()
            .stdin
    );
}

#[test]
fn target_count_and_cumulative_list_reads_are_bounded() {
    use comb_config::ruleset::settings::Error;
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("one.php");
    fs::write(&file, b"INERT").unwrap();
    let mut full = Settings::default();
    full.files = vec![file; 100_000];
    assert!(matches!(
        full.apply(&[b"one.php".to_vec()], d.path()),
        Err(Error::Limit)
    ));
    assert_eq!(full.files.len(), 100_000);
    fs::write(d.path().join("input.txt"), vec![b' '; 4 * 1024 * 1024]).unwrap();
    let args = [b"--file-list=input.txt".to_vec()];
    assert!(
        Settings::default()
            .apply(&args, d.path())
            .unwrap()
            .files
            .is_empty()
    );
    assert!(matches!(
        Settings::default().apply(&[args[0].clone(), args[0].clone()], d.path()),
        Err(Error::Limit)
    ));
}

#[cfg(unix)]
#[test]
fn unix_list_paths_preserve_non_utf8_bytes_and_resolve_symlinks() {
    use std::{
        ffi::OsString,
        os::unix::{ffi::OsStringExt, fs::symlink},
    };
    let d = tempfile::tempdir().unwrap();
    let name = vec![b's', 0xff, b'.', b'p', b'h', b'p'];
    let file = d.path().join(OsString::from_vec(name.clone()));
    fs::write(&file, b"INERT").unwrap();
    symlink(&file, d.path().join("linked.php")).unwrap();
    let mut list = name;
    list.extend_from_slice(b"\nlinked.php\n");
    fs::write(d.path().join("input.txt"), list).unwrap();
    let state = Settings::default()
        .apply(&[b"--file-list=input.txt".to_vec()], d.path())
        .unwrap();
    assert_eq!(state.files, vec![file.canonicalize().unwrap(); 2]);
}
