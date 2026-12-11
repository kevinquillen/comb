use comb_config::{
    persistent::Data,
    ruleset::{
        Mode,
        settings::{Error, Settings},
    },
};
use std::fs;

#[test]
fn bootstrap_lists_resolve_append_and_retain_duplicates_in_both_modes() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("one.php"), b"inert").unwrap();
    fs::write(d.path().join("two.php"), b"inert").unwrap();
    let one = d.path().join("one.php").canonicalize().unwrap();
    let two = d.path().join("two.php").canonicalize().unwrap();
    let root = d.path().canonicalize().unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let state = Settings::default()
            .with_mode(mode)
            .apply(
                &[
                    b"--bootstrap=one.php,two.php,one.php,".to_vec(),
                    b"--bootstrap=one.php".to_vec(),
                ],
                d.path(),
            )
            .unwrap();
        assert_eq!(
            state.bootstrap,
            [
                one.clone(),
                two.clone(),
                one.clone(),
                root.clone(),
                one.clone()
            ]
        );
    }
}

#[test]
fn bootstrap_failures_rollback_and_enforce_cumulative_limits() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("one.php"), b"inert").unwrap();
    let mut data = Data::default();
    data.set(b"bootstrap", Some(b"one.php")).unwrap();
    let initial = Settings::restore(&data);
    assert!(initial.bootstrap.is_empty());
    assert!(
        matches!(initial.apply(&[b"--bootstrap=one.php".to_vec(),b"--bootstrap=missing.php".to_vec()],d.path()),Err(Error::MissingBootstrap(raw)) if raw==b"missing.php")
    );
    assert!(initial.bootstrap.is_empty());
    let mut full = initial.clone();
    full.bootstrap = vec![d.path().to_path_buf(); 100_000];
    assert!(matches!(
        full.apply(&[b"--bootstrap=".to_vec()], d.path()),
        Err(Error::Limit)
    ));
}

#[cfg(unix)]
#[test]
fn bootstrap_symlinks_resolve_and_missing_bytes_remain_raw() {
    use std::os::unix::fs::symlink;
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("one.php"), b"inert").unwrap();
    symlink("one.php", d.path().join("link.php")).unwrap();
    let state = Settings::default()
        .apply(&[b"--bootstrap=link.php".to_vec()], d.path())
        .unwrap();
    assert_eq!(
        state.bootstrap,
        [d.path().join("one.php").canonicalize().unwrap()]
    );
    assert!(
        matches!(Settings::default().apply(&[b"--bootstrap=missing\xff.php".to_vec()],d.path()),Err(Error::MissingBootstrap(raw)) if raw==b"missing\xff.php")
    );
}
