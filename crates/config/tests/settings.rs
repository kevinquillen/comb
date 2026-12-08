use comb_config::ruleset::settings::{Error, ReportWidth, Settings};

#[test]
fn supported_values_apply_and_cli_protection_is_retained() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::default()
        .apply(&[b"--parallel=8".to_vec(), b"--colors".to_vec()], d.path())
        .unwrap();
    let next = state
        .apply(
            &[b"--parallel=2".to_vec(), b"--no-colors".to_vec()],
            d.path(),
        )
        .unwrap();
    assert_eq!(next.parallel, 8);
    assert!(next.colors);
}
#[test]
fn severity_and_quiet_keep_their_upstream_special_cases() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::default()
        .apply(
            &[
                b"--warning-severity=8".to_vec(),
                b"-vvv".to_vec(),
                b"-qvp".to_vec(),
                b"--severity=2".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(state.warning_severity, 2);
    assert_eq!(state.verbosity, 0);
    assert!(!state.show_progress);
    assert!(state.track_time);
}
#[test]
fn values_follow_php_numeric_and_width_rules() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::default()
        .apply(
            &[
                b"--tab-width=12.9tail".to_vec(),
                b"--parallel=-2".to_vec(),
                b"--report-width= 120 ".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(state.tab_width, 12);
    assert_eq!(state.parallel, 1);
    assert_eq!(state.report_width, ReportWidth::Columns(80));
}
#[test]
fn invalid_arguments_and_cache_parents_do_not_return_partial_state() {
    let d = tempfile::tempdir().unwrap();
    assert!(matches!(
        Settings::default().apply(&[b"--parallel".to_vec()], d.path()),
        Err(Error::Unknown(_))
    ));
    assert!(matches!(
        Settings::default().apply(&[b"--cache=missing/file".to_vec()], d.path()),
        Err(Error::CacheParent(_))
    ));
}

#[test]
fn cache_paths_use_batch_cwd_and_lexical_parent_checks_without_writes() {
    let d = tempfile::tempdir().unwrap();
    let sub = d.path().join("sub");
    std::fs::create_dir(&sub).unwrap();
    let state = Settings::default()
        .apply(&[b"--cache=./new.cache".to_vec()], &sub)
        .unwrap();
    let expected = sub.canonicalize().unwrap().join("new.cache");
    assert_eq!(state.cache_file, Some(expected.clone()));
    assert!(!expected.exists());
    assert!(matches!(
        Settings::default().apply(&[b"--cache=missing/.".to_vec()], d.path()),
        Err(Error::CacheParent(_))
    ));
}

#[test]
fn failed_batches_preserve_the_receiver_and_reject_unimplemented_effects() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::default();
    assert!(
        state
            .apply(&[b"--colors".to_vec(), b"--bogus".to_vec()], d.path())
            .is_err()
    );
    assert_eq!(state, Settings::default());
    assert!(matches!(
        state.apply(&[], &d.path().join("missing-cwd")),
        Err(Error::Context(_))
    ));
    assert!(matches!(
        state.apply(&[], std::path::Path::new("relative")),
        Err(Error::Context(_))
    ));
    for option in [
        b"--bootstrap=unsafe.php".as_slice(),
        b"--cache=phar://archive",
        b"--cache=~/file",
        b"-h",
    ] {
        assert!(matches!(
            state.apply(&[option.to_vec()], d.path()),
            Err(Error::Unsupported(_))
        ));
    }
}

#[test]
fn ordered_xml_batches_apply_after_cli_and_keep_first_value_protection() {
    use comb_config::ruleset::{Mode, includes, settings};
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("root.xml"),
        b"<ruleset><arg name='parallel' value='8'/><rule ref='./child.xml'/></ruleset>",
    )
    .unwrap();
    std::fs::write(
        d.path().join("child.xml"),
        b"<ruleset><arg name='colors'/></ruleset>",
    )
    .unwrap();
    let plan = includes::plan(
        &d.path().join("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        None,
    )
    .unwrap();
    let state = settings::apply_plan(&plan, &[b"--parallel=6".to_vec()], d.path()).unwrap();
    assert_eq!(state.parallel, 6);
    assert!(state.colors);
}
