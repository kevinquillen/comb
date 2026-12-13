use comb_config::{
    persistent::Runtime,
    ruleset::{Mode, includes},
    startup,
};
use std::fs;

/// Nested traversal retains missing-reference order/duplicates without returning a plan.
#[test]
fn nested_missing_references_preserve_order_and_leave_initial_runtime_unchanged() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("root.xml"), b"<ruleset><config name='fixture_value' value='changed'/><rule ref='Missing.One.Sniff'/><rule ref='./child.xml'/><rule ref='Missing.One.Sniff'/></ruleset>").unwrap();
    fs::write(
        temp.path().join("child.xml"),
        b"<ruleset><rule ref='Missing.Child.Sniff'/></ruleset>",
    )
    .unwrap();
    let initial = Runtime::default();
    let error = includes::plan_with_runtime(
        &temp.path().join("root.xml"),
        Mode::Check,
        temp.path(),
        temp.path(),
        &initial,
    )
    .unwrap_err();
    assert!(error.phpcs_message(b"\n").is_none());
    match error {
        includes::Error::MissingReferences {
            references,
            selected_sniffs,
            startup_finalized,
        } => {
            assert!(!startup_finalized);
            assert!(!selected_sniffs);
            assert_eq!(
                references,
                [
                    "Missing.One.Sniff",
                    "Missing.Child.Sniff",
                    "Missing.One.Sniff"
                ]
                .map(std::path::PathBuf::from)
            );
        }
        other => panic!("unexpected failure: {other}"),
    }
    assert_eq!(initial.data().get(b"fixture_value"), None);
}

/// Fatal XML parsing supersedes missing references cached in an earlier document.
#[test]
fn later_malformed_xml_supersedes_cached_missing_references() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("root.xml"),
        b"<ruleset><rule ref='Missing.One.Sniff'/><rule ref='./child.xml'/></ruleset>",
    )
    .unwrap();
    fs::write(
        temp.path().join("child.xml"),
        b"<ruleset><rule></arg></ruleset>",
    )
    .unwrap();
    let error = includes::plan(
        &temp.path().join("root.xml"),
        Mode::Check,
        temp.path(),
        temp.path(),
        None,
    )
    .unwrap_err();
    assert!(matches!(error, includes::Error::Xml(_)));
}

/// Filesystem selection is insufficient evidence for the final registration count.
#[test]
fn selected_sniff_paths_do_not_gain_an_unverified_no_sniffs_diagnostic() {
    let temp = tempfile::tempdir().unwrap();
    fs::create_dir_all(temp.path().join("Sniffs/Category")).unwrap();
    let sniff = temp.path().join("Sniffs/Category/OneSniff.php");
    fs::write(&sniff, b"INERT: must not be read as PHP").unwrap();
    let root = temp.path().join("ruleset.xml");
    fs::write(&root, b"<ruleset><rule ref='Missing.One.Sniff'/></ruleset>").unwrap();
    let initial = startup::initialize(
        &[format!("--standard={}", root.display()).into_bytes()],
        temp.path(),
        temp.path(),
        &Default::default(),
    )
    .unwrap();
    let error = startup::load(&initial, Mode::Check, temp.path(), temp.path()).unwrap_err();
    match error {
        startup::LoadError::Plan(
            error @ includes::Error::MissingReferences {
                selected_sniffs: true,
                ..
            },
        ) => assert!(error.phpcs_message(b"\n").is_none()),
        other => panic!("unexpected failure: {other}"),
    }
    assert_eq!(fs::read(sniff).unwrap(), b"INERT: must not be read as PHP");
}

/// The raw-path formatter cannot replace invalid Unix bytes with Unicode text.
#[cfg(unix)]
#[test]
fn missing_reference_diagnostics_preserve_raw_path_bytes() {
    use std::os::unix::ffi::OsStringExt;
    let error = includes::Error::MissingReferences {
        references: vec![std::ffi::OsString::from_vec(b"missing-\xff.xml".to_vec()).into()],
        selected_sniffs: false,
        startup_finalized: true,
    };
    assert_eq!(error.phpcs_message(b"\r\n").unwrap(), b"ERROR: Referenced sniff \"missing-\xff.xml\" does not exist.\r\nERROR: No sniffs were registered.");
}
