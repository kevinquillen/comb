use comb_config::ruleset::{Mode, includes, standards};
use std::{ffi::OsStr, fs, path::Path};

/// Create a disposable standard without executable PHP or sniff registration.
fn standard(path: &Path) {
    fs::create_dir_all(path).unwrap();
    fs::write(path.join("ruleset.xml"), "<ruleset name='DisplayOnly'/>").unwrap();
}

#[test]
fn roots_are_ordered_and_direct_roots_require_matching_directory_name() {
    let d = tempfile::tempdir().unwrap();
    standard(&d.path().join("first/Fixture"));
    standard(&d.path().join("second/Fixture"));
    let roots = [d.path().join("first"), d.path().join("second")];
    assert_eq!(
        standards::locate(OsStr::new("Fixture"), &roots).unwrap(),
        Some(roots[0].join("Fixture/ruleset.xml").canonicalize().unwrap())
    );
    assert_eq!(
        standards::locate(OsStr::new("Fixture"), &[roots[0].join("Fixture")]).unwrap(),
        Some(roots[0].join("Fixture/ruleset.xml").canonicalize().unwrap())
    );
    assert!(
        standards::locate(OsStr::new("DisplayOnly"), &roots)
            .unwrap()
            .is_none()
    );
}

#[test]
fn existing_child_shadows_direct_root_and_missing_rulesets_try_later_roots() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("Fixture");
    standard(&root);
    fs::write(root.join("Fixture"), "not a directory").unwrap();
    assert!(
        standards::locate(OsStr::new("Fixture"), std::slice::from_ref(&root))
            .unwrap()
            .is_none()
    );
    standard(&d.path().join("later/Fixture"));
    assert_eq!(
        standards::locate(OsStr::new("Fixture"), &[root, d.path().join("later")]).unwrap(),
        Some(
            d.path()
                .join("later/Fixture/ruleset.xml")
                .canonicalize()
                .unwrap()
        )
    );
}

#[test]
fn dotted_names_are_not_standards_and_relative_roots_are_explicit_errors() {
    assert!(
        standards::locate(OsStr::new("Fixture.Rule"), &[])
            .unwrap()
            .is_none()
    );
    assert!(standards::locate(OsStr::new("Fixture"), &["relative".into()]).is_err());
}

#[test]
fn include_resolver_does_not_silently_apply_dynamic_installed_paths() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(
        &root,
        "<ruleset><config name='installed_paths' value='./other'/></ruleset>",
    )
    .unwrap();
    assert!(includes::resolve(&root, Mode::Check).is_err());
}

#[test]
fn names_do_not_replace_the_root_prefix() {
    let d = tempfile::tempdir().unwrap();
    standard(&d.path().join("Fixture"));
    let name = format!("{}Fixture", std::path::MAIN_SEPARATOR);
    assert_eq!(
        standards::locate(OsStr::new(&name), &[d.path().to_path_buf()]).unwrap(),
        Some(d.path().join("Fixture/ruleset.xml").canonicalize().unwrap())
    );
}

#[test]
fn named_standard_traversal_still_rejects_automatic_sniffs_and_reserved_internal() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    standard(&d.path().join("vendor/Fixture"));
    fs::write(&root, "<ruleset><rule ref='Fixture'/></ruleset>").unwrap();
    let roots = [d.path().join("vendor")];
    assert_eq!(
        includes::resolve_with_standards(&root, Mode::Check, &roots)
            .unwrap()
            .documents
            .len(),
        2
    );
    fs::create_dir(d.path().join("vendor/Fixture/Sniffs")).unwrap();
    assert!(includes::resolve_with_standards(&root, Mode::Check, &roots).is_err());
    standard(&d.path().join("vendor/Internal"));
    fs::write(&root, "<ruleset><rule ref='Internal'/></ruleset>").unwrap();
    assert!(includes::resolve_with_standards(&root, Mode::Check, &roots).is_err());
}

#[test]
fn invalid_root_context_is_rejected_even_when_no_named_reference_is_used() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, "<ruleset/>").unwrap();
    assert!(includes::resolve_with_standards(&root, Mode::Check, &["relative".into()]).is_err());
}
