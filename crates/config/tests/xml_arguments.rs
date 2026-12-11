use comb_config::ruleset::{Mode, arguments::Selector, parse};
use std::path::Path;

#[test]
fn parent_aliases_filter_individual_child_bytes_without_collapsing_equal_depth() {
    let root = parse(
        Path::new("root.xml"),
        b"<ruleset><arg name='warning-severity' value='5'/></ruleset>",
    )
    .unwrap();
    let child = parse(
        Path::new("child.xml"),
        b"<ruleset><arg value='npsw'/><arg name='colors'/><arg name='no-colors'/></ruleset>",
    )
    .unwrap();
    let mut selector = Selector::default();
    assert_eq!(
        selector.select(&root, Mode::Check, 0)[0].token,
        b"--warning-severity=5"
    );
    assert_eq!(
        selector
            .select(&child, Mode::Check, 2)
            .into_iter()
            .map(|a| a.token)
            .collect::<Vec<_>>(),
        vec![
            b"-ps".to_vec(),
            b"--colors".to_vec(),
            b"--no-colors".to_vec()
        ]
    );
}

#[test]
fn raw_selection_preserves_missing_empty_names_values_and_utf8_bytes() {
    let document = parse(Path::new("root.xml"), "<ruleset><arg name='' value=''/><arg name='report-width'/><arg name='report-width' value=''/><arg value='é'/></ruleset>".as_bytes()).unwrap();
    let args = Selector::default().select(&document, Mode::Check, 0);
    assert_eq!(
        args.into_iter().map(|a| a.token).collect::<Vec<_>>(),
        vec![
            b"--=".to_vec(),
            b"--report-width".to_vec(),
            b"--report-width=".to_vec(),
            "-é".as_bytes().to_vec()
        ]
    );
}

#[test]
fn deferred_batches_apply_after_children_and_strict_resolution_stays_closed() {
    use comb_config::ruleset::includes;
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("root.xml"),
        b"<ruleset><arg name='parallel' value='8'/><rule ref='./child.xml'/></ruleset>",
    )
    .unwrap();
    std::fs::write(
        d.path().join("child.xml"),
        b"<ruleset><arg name='colors'/><arg name='parallel' value='3'/></ruleset>",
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
    assert_eq!(plan.arguments.len(), 2);
    assert_eq!(plan.arguments[0].arguments[0].token, b"--colors");
    assert_eq!(plan.arguments[1].arguments[0].token, b"--parallel=8");
    assert!(includes::resolve(&d.path().join("root.xml"), Mode::Check).is_err());
}

#[test]
fn mode_filters_and_deferred_origins_survive_selection() {
    use comb_config::Origin;
    let doc = parse(Path::new("ruleset.xml"), b"<ruleset><arg name='colors' phpcs-only='true'/><arg name='no-colors' phpcbf-only='true'/><arg value=''/></ruleset>").unwrap();
    for (mode, token) in [
        (Mode::Check, b"--colors".as_slice()),
        (Mode::Fix, b"--no-colors".as_slice()),
    ] {
        let selected = Selector::default().select(&doc, mode, 0);
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].token, token);
        let Origin::Ruleset { bytes, .. } = &selected[0].origin else {
            panic!("expected XML origin");
        };
        assert!(doc.source[bytes.clone()].starts_with(b"<arg "));
    }
}

#[test]
fn unknown_and_traversal_affecting_arguments_fail_the_plan() {
    use comb_config::ruleset::includes;
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    for directive in [
        "<arg name='runtime-set' value='installed_paths elsewhere'/>",
        "<arg name='config-show' value='Other'/>",
        "<arg name='config-delete' value='unsafe'/>",
        "<arg name='unknown-option'/>",
        "<arg value='d'/>",
        "<arg value='h'/>",
    ] {
        std::fs::write(&root, format!("<ruleset>{directive}</ruleset>")).unwrap();
        assert!(matches!(
            includes::plan(&root, Mode::Check, d.path(), d.path(), None),
            Err(includes::Error::Unsupported(_))
        ));
    }
}
