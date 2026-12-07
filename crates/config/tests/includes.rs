use comb_config::ruleset::{
    Mode,
    includes::{self, Error},
};
use std::{fs, path::Path};

/// Materialize only disposable XML files; no user working directory is changed.
fn write(root: &Path, name: &str, source: &str) {
    let path = root.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, source).unwrap();
}

#[test]
fn parent_config_wins_even_when_written_after_include_and_duplicates_remain_visits() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "root.xml",
        "<ruleset><rule ref='./child.xml'/><rule ref='./child.xml'/><config name='value' value='parent'/></ruleset>",
    );
    write(
        d.path(),
        "child.xml",
        "<ruleset><config name='value' value='child'/></ruleset>",
    );
    let result = includes::resolve(&d.path().join("root.xml"), Mode::Check).unwrap();
    assert_eq!(result.documents.len(), 3);
    assert_eq!(result.configs[0].value, b"parent");
    assert_eq!(result.configs[0].depth, 0);
}

#[test]
fn cycles_and_missing_paths_fail_without_partial_results() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "root.xml",
        "<ruleset><rule ref='./root.xml'/></ruleset>",
    );
    assert!(matches!(
        includes::resolve(&d.path().join("root.xml"), Mode::Check),
        Err(Error::Cycle(_))
    ));
    write(
        d.path(),
        "root.xml",
        "<ruleset><rule ref='./missing.xml'/></ruleset>",
    );
    assert!(matches!(
        includes::resolve(&d.path().join("root.xml"), Mode::Check),
        Err(Error::Io(_))
    ));
}

#[test]
fn unsupported_active_operations_are_never_silently_dropped() {
    let d = tempfile::tempdir().unwrap();
    for child in [
        "<autoload>evil.php</autoload>",
        "<arg name='colors'/>",
        "<rule ref='PSR12'/>",
        "<rule ref='./child.xml'><severity>0</severity></rule>",
    ] {
        write(d.path(), "root.xml", &format!("<ruleset>{child}</ruleset>"));
        assert!(matches!(
            includes::resolve(&d.path().join("root.xml"), Mode::Check),
            Err(Error::Unsupported(_))
        ));
    }
    assert!(!d.path().join("evil.php").exists());
}

#[test]
fn inactive_operations_are_not_executed_and_repeated_visits_are_bounded() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "root.xml",
        "<ruleset><autoload phpcbf-only='true'>evil.php</autoload></ruleset>",
    );
    assert!(includes::resolve(&d.path().join("root.xml"), Mode::Check).is_ok());
    assert!(includes::resolve(&d.path().join("root.xml"), Mode::Fix).is_err());
    write(d.path(), "child.xml", "<ruleset/>");
    write(
        d.path(),
        "root.xml",
        &format!(
            "<ruleset>{}</ruleset>",
            "<rule ref='./child.xml'/>".repeat(256)
        ),
    );
    assert!(matches!(
        includes::resolve(&d.path().join("root.xml"), Mode::Check),
        Err(Error::Limit)
    ));
}

#[cfg(unix)]
#[test]
fn symlink_cycles_use_physical_identity_and_relative_includes_use_target_parent() {
    let d = tempfile::tempdir().unwrap();
    write(
        d.path(),
        "real/root.xml",
        "<ruleset><rule ref='./child.xml'/></ruleset>",
    );
    write(d.path(), "real/child.xml", "<ruleset/>");
    std::os::unix::fs::symlink("real/root.xml", d.path().join("alias.xml")).unwrap();
    let result = includes::resolve(&d.path().join("alias.xml"), Mode::Check).unwrap();
    assert_eq!(
        result.documents[1].path,
        d.path().join("real/child.xml").canonicalize().unwrap()
    );
    write(
        d.path(),
        "real/child.xml",
        "<ruleset><rule ref='../alias.xml'/></ruleset>",
    );
    assert!(matches!(
        includes::resolve(&d.path().join("alias.xml"), Mode::Check),
        Err(Error::Cycle(_))
    ));
}
