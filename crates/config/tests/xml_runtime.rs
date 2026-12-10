use comb_config::{
    persistent::{Data, Error as DataError, Runtime},
    ruleset::{Mode, includes},
};
use std::fs;

#[test]
fn protected_paths_control_lookup_and_rejected_xml_retains_provenance() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    let standard = d.path().join("vendor/Fixture");
    fs::create_dir_all(standard.join("Sniffs/Category")).unwrap();
    fs::write(standard.join("ruleset.xml"), b"<ruleset/>").unwrap();
    let sniff = standard.join("Sniffs/Category/OneSniff.php");
    fs::write(&sniff, b"INERT").unwrap();
    fs::write(&root, b"<ruleset><config name='installed_paths' value='phar://unsupported'/><rule ref='Fixture'/></ruleset>").unwrap();
    let mut initial = Runtime::default();
    initial.set_runtime(b"installed_paths", b"vendor").unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let plan = includes::plan_with_runtime(&root, mode, d.path(), d.path(), &initial).unwrap();
        assert_eq!(plan.sniffs, [sniff.canonicalize().unwrap()]);
        assert_eq!(plan.runtime, initial);
        assert_eq!(plan.resolution.configs[0].value, b"phar://unsupported");
        assert!(matches!(&plan.resolution.configs[0].origin,
            comb_config::Origin::Ruleset { path, .. } if path == &root.canonicalize().unwrap()));
    }
    assert!(includes::plan(&root, Mode::Check, d.path(), d.path(), Some("vendor")).is_err());
}

#[test]
fn selected_xml_depth_and_effective_runtime_values_remain_distinct() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset><config name='protected' value='parent'/><config name='other' value='first'/><config name='other' value='last'/><rule ref='./child.xml'/></ruleset>").unwrap();
    fs::write(d.path().join("child.xml"), b"<ruleset><config name='protected' value='child'/><config name='other' value='child'/><config name='child' value='accepted'/></ruleset>").unwrap();
    let mut data = Data::default();
    data.set(b"other", Some(b"stored")).unwrap();
    let mut initial = Runtime::new(data);
    initial.set_runtime(b"protected", b"").unwrap();
    let snapshot = initial.clone();
    let mut plan =
        includes::plan_with_runtime(&root, Mode::Check, d.path(), d.path(), &initial).unwrap();
    assert_eq!(plan.runtime.data().get(b"protected"), Some(b"".as_slice()));
    assert_eq!(plan.runtime.data().get(b"other"), Some(b"last".as_slice()));
    assert_eq!(
        plan.runtime.data().get(b"child"),
        Some(b"accepted".as_slice())
    );
    assert_eq!(plan.resolution.configs[0].value, b"parent");
    assert_eq!(plan.resolution.configs[0].depth, 0);
    assert!(!plan.runtime.set(b"protected", None).unwrap());
    assert!(plan.runtime.set(b"other", Some(b"later")).unwrap());
    assert_eq!(initial, snapshot);
}

#[test]
fn config_limits_bad_paths_and_failed_traversal_preserve_initial_state() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset><config name='new' value='x'/></ruleset>").unwrap();
    let mut data = Data::default();
    data.set(b"full", Some(&vec![b'x'; 8 * 1024 * 1024 - 4]))
        .unwrap();
    let full = Runtime::new(data);
    assert!(matches!(
        includes::plan_with_runtime(&root, Mode::Check, d.path(), d.path(), &full),
        Err(includes::Error::Config(DataError::Limit))
    ));
    assert!(full.data().get(b"new").is_none());
    let mut invalid = Runtime::default();
    invalid
        .set_runtime(b"installed_paths", b"vendor\xff")
        .unwrap();
    assert!(matches!(
        includes::plan_with_runtime(&root, Mode::Check, d.path(), d.path(), &invalid),
        Err(includes::Error::Unsupported(_))
    ));
    fs::write(
        &root,
        b"<ruleset><config name='new' value='x'/><rule ref='./root.xml'/></ruleset>",
    )
    .unwrap();
    let initial = Runtime::default();
    assert!(matches!(
        includes::plan_with_runtime(&root, Mode::Check, d.path(), d.path(), &initial),
        Err(includes::Error::Cycle(_))
    ));
    assert_eq!(initial, Runtime::default());
}
