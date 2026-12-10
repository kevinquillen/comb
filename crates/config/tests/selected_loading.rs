use comb_config::{
    persistent::{Data, Runtime},
    ruleset::{Mode, includes},
    startup,
};
use std::fs;

#[test]
fn loaded_roots_share_settings_and_preserve_duplicate_sniff_selections() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("Sniffs/Category")).unwrap();
    fs::write(d.path().join("Sniffs/Category/OneSniff.php"), b"INERT").unwrap();
    fs::write(d.path().join("first.xml"), b"<ruleset name='First'><arg name='standard' value='Unknown'/><arg name='parallel' value='2'/><config name='key' value='first'/></ruleset>").unwrap();
    fs::write(d.path().join("second.xml"), b"<ruleset name='Second'><arg name='encoding' value='ASCII'/><arg name='parallel' value='8'/><config name='key' value='second'/></ruleset>").unwrap();
    let initial = startup::initialize(
        &[b"--standard=first.xml,second.xml".to_vec()],
        d.path(),
        d.path(),
        &Data::default(),
    )
    .unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let loaded = startup::load(&initial, mode, d.path(), d.path()).unwrap();
        assert_eq!(loaded.selected.name, b"First, Second");
        assert_eq!(loaded.selected.paths.len(), 2);
        assert_eq!(loaded.selected.plan.sniffs.len(), 2);
        assert_eq!(
            loaded.selected.plan.sniffs[0],
            loaded.selected.plan.sniffs[1]
        );
        assert_eq!(loaded.settings.parallel, 2);
        assert_eq!(loaded.settings.encoding, b"ascii");
        assert_eq!(loaded.settings.standards, [b"Unknown".to_vec()]);
        assert_eq!(
            loaded.selected.plan.runtime.data().get(b"key"),
            Some(b"second".as_slice())
        );
        assert_eq!(
            initial.settings.standards,
            [b"first.xml".to_vec(), b"second.xml".to_vec()]
        );
        assert!(initial.runtime.data().get(b"key").is_none());
    }
}

#[test]
fn named_roots_are_resolved_before_xml_changes_paths_for_later_references() {
    let d = tempfile::tempdir().unwrap();
    for path in ["first/Alpha", "first/Beta", "second/Beta"] {
        fs::create_dir_all(d.path().join(path)).unwrap();
    }
    fs::write(d.path().join("first/Alpha/ruleset.xml"), b"<ruleset name='Alpha'><config name='installed_paths' value='./second'/><rule ref='Beta'/></ruleset>").unwrap();
    fs::write(
        d.path().join("first/Beta/ruleset.xml"),
        b"<ruleset name='First Beta'/>",
    )
    .unwrap();
    fs::write(
        d.path().join("second/Beta/ruleset.xml"),
        b"<ruleset name='Second Beta'/>",
    )
    .unwrap();
    let mut data = Data::default();
    data.set(b"installed_paths", Some(b"./first")).unwrap();
    let initial = Runtime::new(data);
    let result = includes::plan_selected(
        &[b"Alpha".to_vec(), b"Beta".to_vec()],
        Mode::Check,
        d.path(),
        d.path(),
        &initial,
    )
    .unwrap();
    assert_eq!(result.name, b"Alpha, First Beta");
    assert_eq!(
        result.paths[1],
        d.path()
            .join("first/Beta/ruleset.xml")
            .canonicalize()
            .unwrap()
    );
    assert_eq!(
        result.plan.resolution.documents[1].path,
        d.path()
            .join("second/Beta/ruleset.xml")
            .canonicalize()
            .unwrap()
    );
    assert_eq!(result.plan.resolution.documents[2].path, result.paths[1]);
    assert_eq!(
        initial.data().get(b"installed_paths"),
        Some(b"./first".as_slice())
    );
}

#[test]
fn all_root_validation_precedes_xml_and_failures_return_no_partial_state() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("bad.xml"), b"not XML").unwrap();
    fs::write(d.path().join("wrong.txt"), b"<ruleset/>").unwrap();
    let initial = Runtime::default();
    let plan = |roots: &[Vec<u8>]| {
        includes::plan_selected(roots, Mode::Check, d.path(), d.path(), &initial)
    };
    assert!(
        matches!(plan(&[b"bad.xml".to_vec(), b"Missing".to_vec()]), Err(includes::Error::MissingStandard(v)) if v == b"Missing")
    );
    assert!(matches!(
        plan(&[b"bad.xml".to_vec()]),
        Err(includes::Error::Xml(_))
    ));
    assert!(matches!(
        plan(&[b"wrong.txt".to_vec()]),
        Err(includes::Error::MissingStandard(_))
    ));
    assert!(matches!(plan(&[]), Err(includes::Error::NoStandards)));
    assert!(matches!(
        plan(&vec![b"bad.xml".to_vec(); 257]),
        Err(includes::Error::Limit)
    ));
    assert!(matches!(
        plan(&[b"phar://unsafe".to_vec()]),
        Err(includes::Error::Unsupported(_))
    ));
    fs::write(
        d.path().join("cycle.xml"),
        b"<ruleset><config name='key' value='changed'/><rule ref='./cycle.xml'/></ruleset>",
    )
    .unwrap();
    assert!(matches!(
        plan(&[b"cycle.xml".to_vec()]),
        Err(includes::Error::Cycle(_))
    ));
    assert_eq!(initial, Runtime::default());
}

#[cfg(unix)]
#[test]
fn symlinked_installed_markers_keep_runner_validation_separate_from_selection() {
    use std::os::unix::fs::symlink;
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("vendor/Fixture")).unwrap();
    fs::write(
        d.path().join("vendor/Fixture/other.xml"),
        b"<ruleset name='Installed'/>",
    )
    .unwrap();
    symlink("other.xml", d.path().join("vendor/Fixture/ruleset.xml")).unwrap();
    let mut data = Data::default();
    data.set(b"installed_paths", Some(b"vendor")).unwrap();
    let runtime = Runtime::new(data);
    let roots = [b"Fixture".to_vec()];
    assert!(matches!(
        includes::plan_selected(&roots, Mode::Check, d.path(), d.path(), &runtime),
        Err(includes::Error::MissingStandard(_))
    ));
    fs::create_dir(d.path().join("Fixture")).unwrap();
    fs::write(
        d.path().join("Fixture/ruleset.xml"),
        b"<ruleset name='Fallback'/>",
    )
    .unwrap();
    let loaded =
        includes::plan_selected(&roots, Mode::Check, d.path(), d.path(), &runtime).unwrap();
    assert_eq!(loaded.name, b"Installed");
    assert_eq!(
        loaded.paths,
        [d.path()
            .join("vendor/Fixture/other.xml")
            .canonicalize()
            .unwrap()]
    );
}
