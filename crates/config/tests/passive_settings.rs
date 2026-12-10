use comb_config::ruleset::settings::{Error, ExtensionKey, Settings};
use std::fs;

#[test]
fn ignore_splitting_preserves_escape_runs_and_php_key_identity() {
    let dir = tempfile::tempdir().unwrap();
    for slashes in 0..=6 {
        let prefix = format!("left{}", "\\".repeat(slashes));
        let token = format!("--ignore={prefix},right,last").into_bytes();
        let state = Settings::default().apply(&[token], dir.path()).unwrap();
        let first = if slashes == 0 || slashes == 2 {
            prefix
        } else {
            format!("{prefix},right")
        };
        assert_eq!(state.ignored[0], ExtensionKey::Bytes(first.into_bytes()));
        assert_eq!(
            state.ignored.len(),
            if slashes == 0 || slashes == 2 { 3 } else { 2 }
        );
    }
    let state = Settings::default()
        .apply(
            &[b"--ignore=0,01,-2,+3, x ,x,\0raw\xff\x0b,\x0cform\x0c".to_vec()],
            dir.path(),
        )
        .unwrap();
    assert_eq!(
        state.ignored,
        [
            ExtensionKey::Integer(0),
            ExtensionKey::Bytes(b"01".to_vec()),
            ExtensionKey::Integer(-2),
            ExtensionKey::Bytes(b"+3".to_vec()),
            ExtensionKey::Bytes(b"x".to_vec()),
            ExtensionKey::Bytes(b"raw\xff".to_vec()),
            ExtensionKey::Bytes(b"\x0cform\x0c".to_vec())
        ]
    );
}

#[test]
fn passive_values_are_protected_transactional_and_bounded() {
    let dir = tempfile::tempdir().unwrap();
    let initial = Settings::default();
    let state = initial
        .apply(
            &[
                b"--ignore=".to_vec(),
                b"--suffix= raw\xff ".to_vec(),
                b"--basepath=".to_vec(),
                b"--ignore-annotations".to_vec(),
            ],
            dir.path(),
        )
        .unwrap();
    assert!(!state.annotations);
    assert_eq!(state.suffix, b" raw\xff ");
    assert_eq!(state.basepath, None);
    assert_eq!(
        state
            .apply(
                &[
                    b"--ignore=later".to_vec(),
                    b"--suffix=later".to_vec(),
                    b"--basepath=missing".to_vec()
                ],
                dir.path()
            )
            .unwrap(),
        state
    );
    assert!(
        initial
            .apply(
                &[
                    b"--ignore-annotations".to_vec(),
                    b"--basepath=missing".to_vec()
                ],
                dir.path()
            )
            .is_err()
    );
    assert!(initial.annotations);
    assert!(matches!(
        initial.apply(
            &[format!("--ignore={}last", "x,".repeat(100_000)).into_bytes()],
            dir.path()
        ),
        Err(Error::Limit)
    ));
}

#[test]
fn basepath_resolves_at_the_reached_batch_cwd_and_requires_a_directory() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("child")).unwrap();
    fs::write(dir.path().join("file.php"), b"inert").unwrap();
    let state = Settings::default()
        .apply(&[b"--basepath=child".to_vec()], dir.path())
        .unwrap();
    assert_eq!(
        state.basepath,
        Some(dir.path().join("child").canonicalize().unwrap())
    );
    assert!(
        Settings::default()
            .apply(&[b"--basepath=file.php".to_vec()], dir.path())
            .is_err()
    );
    let late = Settings::default()
        .apply(&[b"--basepath=.".to_vec()], &dir.path().join("child"))
        .unwrap();
    assert_eq!(state.basepath, late.basepath);
}

#[cfg(unix)]
#[test]
fn basepath_canonicalizes_symlinks_and_preserves_invalid_path_bytes() {
    use std::{
        ffi::OsString,
        os::unix::{ffi::OsStringExt, fs::symlink},
    };
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("target")).unwrap();
    symlink("target", dir.path().join("link")).unwrap();
    let state = Settings::default()
        .apply(&[b"--basepath=link".to_vec()], dir.path())
        .unwrap();
    assert_eq!(
        state.basepath,
        Some(dir.path().join("target").canonicalize().unwrap())
    );
    let missing = OsString::from_vec(b"missing\xff".to_vec());
    assert!(!dir.path().join(missing).exists());
    let error = Settings::default()
        .apply(&[b"--basepath=missing\xff".to_vec()], dir.path())
        .unwrap_err();
    assert!(matches!(error, Error::Basepath(bytes) if bytes == b"missing\xff"));
}
