use comb_config::ruleset::{
    Mode,
    settings::{ExtensionKey, Settings},
};
use std::fs;

#[test]
fn default_output_is_mode_specific_protected_and_never_written() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::default()
        .apply(&[b"--report-file=out.txt".to_vec()], d.path())
        .unwrap();
    assert_eq!(
        state.report_file,
        Some(d.path().canonicalize().unwrap().join("out.txt"))
    );
    assert!(!d.path().join("out.txt").exists());
    assert_eq!(state.reports, Settings::default().reports);
    assert_eq!(
        state
            .apply(&[b"--report-file=missing/out.txt".to_vec()], d.path())
            .unwrap(),
        state
    );
    let fix = Settings::default()
        .with_mode(Mode::Fix)
        .apply(&[b"--report-file=missing/out.txt".to_vec()], d.path())
        .unwrap();
    assert_eq!(fix.report_file, None);
}

#[test]
fn named_outputs_merge_string_keys_and_reindex_numeric_keys() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::default()
        .apply(
            &[
                b"--report=7,json".to_vec(),
                b"--report-7=one.txt".to_vec(),
                b"--report-json=two.txt".to_vec(),
                b"--report-7=three.txt".to_vec(),
                b"--report=full".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(
        state.reports.iter().map(|(k, _)| k).collect::<Vec<_>>(),
        [
            &ExtensionKey::Integer(0),
            &ExtensionKey::Bytes(b"json".to_vec()),
            &ExtensionKey::Integer(1),
            &ExtensionKey::Integer(2)
        ]
    );
    assert!(state.reports[1].1.as_ref().unwrap().ends_with("two.txt"));
    assert_eq!(fs::read_dir(d.path()).unwrap().count(), 0);
}

#[test]
fn invalid_outputs_rollback_settings_and_protected_lists_still_validate_named_paths() {
    let d = tempfile::tempdir().unwrap();
    let initial = Settings::default()
        .apply(&[b"--report=json".to_vec()], d.path())
        .unwrap();
    assert!(
        initial
            .apply(&[b"--report-full=missing/out.txt".to_vec()], d.path())
            .is_err()
    );
    assert!(
        initial
            .apply(&[b"--report-json=".to_vec()], d.path())
            .is_err()
    );
    assert_eq!(initial.report_file, None);
    assert_eq!(
        initial.reports,
        [(ExtensionKey::Bytes(b"json".to_vec()), None)]
    );
}

#[cfg(unix)]
#[test]
fn existing_file_symlinks_resolve_only_for_default_outputs() {
    use std::os::unix::fs::symlink;
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("target.txt"), b"unchanged").unwrap();
    symlink("target.txt", d.path().join("link.txt")).unwrap();
    let state = Settings::default()
        .apply(
            &[
                b"--report-file=link.txt".to_vec(),
                b"--report-json=link.txt".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(
        state.report_file,
        Some(d.path().join("target.txt").canonicalize().unwrap())
    );
    assert_eq!(
        state.reports[0].1,
        Some(d.path().canonicalize().unwrap().join("link.txt"))
    );
    assert_eq!(fs::read(d.path().join("target.txt")).unwrap(), b"unchanged");
}

#[test]
fn startup_mode_is_retained_through_xml_application() {
    use comb_config::{persistent::Data, startup};
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("phpcs.xml"),b"<ruleset><arg name='report-file' value='missing/out.txt'/><arg name='report-json' value='out.json'/></ruleset>").unwrap();
    let initial = startup::initialize_in_mode(
        &[b"--report-file=missing/cli.txt".to_vec()],
        d.path(),
        d.path(),
        &Data::default(),
        Mode::Fix,
    )
    .unwrap();
    let loaded = startup::load(&initial, Mode::Fix, d.path(), d.path()).unwrap();
    assert!(loaded.settings.report_file.is_none());
    assert!(
        loaded.settings.reports[0]
            .1
            .as_ref()
            .unwrap()
            .ends_with("out.json")
    );
    assert!(!d.path().join("out.json").exists());
}
