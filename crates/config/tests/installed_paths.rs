use comb_config::ruleset::{Mode, includes, standards};
use std::fs;

#[test]
fn settings_preserve_empty_entries_duplicates_and_non_dot_paths() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path();
    assert_eq!(
        standards::installed_paths(root, None).unwrap(),
        vec![root.join("src/Standards")]
    );
    assert_eq!(
        standards::installed_paths(root, Some(",bare, bare,bare,")).unwrap(),
        vec![
            root.join("src/Standards"),
            "".into(),
            "bare".into(),
            " bare".into(),
            "bare".into(),
            "".into()
        ]
    );
}

#[test]
fn dot_entries_resolve_at_installation_and_missing_entries_are_excluded() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("vendor")).unwrap();
    fs::write(d.path().join("file"), b"").unwrap();
    assert_eq!(
        standards::installed_paths(d.path(), Some("./missing,./vendor,./file")).unwrap(),
        vec![
            d.path().join("src/Standards"),
            d.path().join("vendor").canonicalize().unwrap(),
            d.path().join("file").canonicalize().unwrap()
        ]
    );
    assert!(standards::installed_paths(std::path::Path::new("relative"), None).is_err());
}

#[test]
fn child_registry_changes_apply_to_later_parent_references() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("vendor/Fixture")).unwrap();
    fs::write(d.path().join("vendor/Fixture/ruleset.xml"), b"<ruleset/>").unwrap();
    fs::write(
        d.path().join("root.xml"),
        b"<ruleset><rule ref='./child.xml'/><rule ref='Fixture'/></ruleset>",
    )
    .unwrap();
    fs::write(
        d.path().join("child.xml"),
        b"<ruleset><config name='installed_paths' value='./vendor'/></ruleset>",
    )
    .unwrap();
    let result = includes::resolve_with_installation(
        &d.path().join("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        None,
    )
    .unwrap();
    assert_eq!(result.documents.len(), 3);
    assert_eq!(result.configs[0].value, b"./vendor");
}

#[test]
fn context_must_be_absolute_even_without_named_rules() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset/>").unwrap();
    assert!(
        includes::resolve_with_installation(
            &root,
            Mode::Check,
            d.path(),
            std::path::Path::new("relative"),
            None
        )
        .is_err()
    );
}

#[test]
fn bundled_root_precedes_settings_and_calls_do_not_share_registry_state() {
    let d = tempfile::tempdir().unwrap();
    for location in ["src/Standards/Fixture", "vendor/Fixture"] {
        fs::create_dir_all(d.path().join(location)).unwrap();
        fs::write(d.path().join(location).join("ruleset.xml"), b"<ruleset/>").unwrap();
    }
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset><rule ref='Fixture'/></ruleset>").unwrap();
    let first =
        includes::resolve_with_installation(&root, Mode::Check, d.path(), d.path(), Some("vendor"))
            .unwrap();
    assert_eq!(
        first.documents[1].path,
        d.path()
            .join("src/Standards/Fixture/ruleset.xml")
            .canonicalize()
            .unwrap()
    );
    let empty_installation = d.path().join("empty-installation");
    assert!(
        includes::resolve_with_installation(
            &root,
            Mode::Check,
            &empty_installation,
            d.path(),
            None
        )
        .is_err()
    );
    let second = includes::resolve_with_installation(
        &root,
        Mode::Check,
        &empty_installation,
        d.path(),
        Some("vendor"),
    )
    .unwrap();
    assert_eq!(
        second.documents[1].path,
        d.path()
            .join("vendor/Fixture/ruleset.xml")
            .canonicalize()
            .unwrap()
    );
}

#[test]
fn unsupported_registry_roots_and_sniffs_fail_without_partial_resolution() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset><rule ref='Fixture'/></ruleset>").unwrap();
    for value in ["phar://extension", "~/extension", "bad\0path"] {
        assert!(
            includes::resolve_with_installation(
                &root,
                Mode::Check,
                d.path(),
                d.path(),
                Some(value)
            )
            .is_err()
        );
    }
    fs::create_dir_all(d.path().join("vendor/Fixture/Sniffs")).unwrap();
    fs::write(d.path().join("vendor/Fixture/ruleset.xml"), b"<ruleset/>").unwrap();
    assert!(
        includes::resolve_with_installation(&root, Mode::Check, d.path(), d.path(), Some("vendor"))
            .is_err()
    );
}

#[test]
fn relative_entry_point_uses_explicit_cwd() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("root.xml"), b"<ruleset/>").unwrap();
    let result = includes::resolve_with_installation(
        std::path::Path::new("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        None,
    )
    .unwrap();
    assert_eq!(
        result.documents[0].path,
        d.path().join("root.xml").canonicalize().unwrap()
    );
}

#[test]
fn empty_root_before_a_valid_root_does_not_fail_lookup_context_validation() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("vendor/CombFixture")).unwrap();
    fs::write(
        d.path().join("vendor/CombFixture/ruleset.xml"),
        b"<ruleset/>",
    )
    .unwrap();
    fs::write(
        d.path().join("root.xml"),
        b"<ruleset><rule ref='CombFixture'/></ruleset>",
    )
    .unwrap();
    let result = includes::resolve_with_installation(
        &d.path().join("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        Some(",vendor,"),
    )
    .unwrap();
    assert_eq!(result.documents.len(), 2);
}

#[cfg(unix)]
#[test]
fn split_entries_preserve_non_utf8_names_without_creating_invalid_paths() {
    use std::os::unix::ffi::OsStringExt;
    let d = tempfile::tempdir().unwrap();
    let raw = std::path::PathBuf::from(std::ffi::OsString::from_vec(b"vendor\xff".to_vec()));
    let roots = comb_config::ruleset::standards::installed_path_entries(
        d.path(),
        &[raw.clone(), std::path::PathBuf::new()],
    )
    .unwrap();
    assert_eq!(roots[1], raw);
    assert!(roots[2].as_os_str().is_empty());
}
