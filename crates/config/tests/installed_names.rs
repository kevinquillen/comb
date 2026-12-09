use comb_config::ruleset::standards::{EnumerationError, installed_names};
use std::{ffi::OsString, fs, path::Path};

/// Create only an inert marker; enumeration must not parse the document.
fn marker(path: &Path) {
    fs::create_dir_all(path).unwrap();
    fs::write(path.join("ruleset.xml"), b"malformed\0XML").unwrap();
}

#[test]
fn roots_sort_locally_and_keep_first_exact_name_position() {
    let d = tempfile::tempdir().unwrap();
    for name in ["Rule10", "Rule2", "Rule1", ".Hidden", "Generic"] {
        marker(&d.path().join("first").join(name));
    }
    marker(&d.path().join("second/AAA"));
    marker(&d.path().join("second/Rule1"));
    let roots = [d.path().join("first"), d.path().join("second")];
    assert_eq!(
        installed_names(&roots, false).unwrap(),
        [".Hidden", "Rule1", "Rule2", "Rule10", "AAA"].map(OsString::from)
    );
    assert_eq!(
        installed_names(&[d.path().join("first/Generic")], false).unwrap(),
        [OsString::from("Generic")]
    );
    assert!(
        installed_names(&roots, true)
            .unwrap()
            .contains(&"Generic".into())
    );
}

#[test]
fn direct_roots_shadow_children_and_invalid_context_is_rejected_upfront() {
    let d = tempfile::tempdir().unwrap();
    marker(&d.path().join("Outer"));
    marker(&d.path().join("Outer/Inner"));
    assert_eq!(
        installed_names(&[d.path().join("Outer")], false).unwrap(),
        [OsString::from("Outer")]
    );
    assert!(matches!(
        installed_names(&[d.path().join("Outer"), "relative".into()], false),
        Err(EnumerationError::RelativeRoot(_))
    ));
    assert!(
        installed_names(&[d.path().join("missing")], false)
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        installed_names(&vec![d.path().to_path_buf(); 100_001], false),
        Err(EnumerationError::Limit)
    ));
}

#[cfg(unix)]
#[test]
fn linked_direct_roots_retain_lexical_names_and_dot_basenames() {
    let d = tempfile::tempdir().unwrap();
    marker(&d.path().join("Real"));
    std::os::unix::fs::symlink("Real", d.path().join("Alias")).unwrap();
    assert_eq!(
        installed_names(&[d.path().join("Alias")], false).unwrap(),
        [OsString::from("Alias")]
    );
    let mut dot = d.path().join("Real").into_os_string();
    dot.push("/.");
    assert_eq!(
        installed_names(&[dot.into()], false).unwrap(),
        [OsString::from(".")]
    );
}
