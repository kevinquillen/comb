use comb_config::{
    Origin,
    ruleset::{Mode, includes, settings},
};
use std::fs;

#[test]
fn file_defaults_ignore_mode_flags_and_keep_source_origins() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    fs::write(&root,b"<ruleset><file phpcs-only='false' phpcbf-only='false'>one.php</file><file>one.php</file></ruleset>").unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let plan = includes::plan(&root, mode, d.path(), d.path(), None).unwrap();
        assert_eq!(plan.arguments.len(), 1);
        assert!(plan.arguments[0].arguments.is_empty());
        assert_eq!(plan.arguments[0].file_defaults.len(), 2);
        let Origin::Ruleset { path, bytes, .. } = &plan.arguments[0].file_defaults[0].origin else {
            panic!("expected XML origin")
        };
        assert!(fs::read(path).unwrap()[bytes.clone()].starts_with(b"<file "));
        let state = settings::apply_plan(&plan, &[], d.path()).unwrap();
        assert_eq!(
            state.files,
            vec![d.path().join("one.php").canonicalize().unwrap(); 2]
        );
    }
}

#[test]
fn file_default_condition_precedes_the_current_argument_batch() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    fs::write(d.path().join("two.php"), b"INERT").unwrap();
    fs::write(d.path().join("input.txt"), b"one.php\n").unwrap();
    let root = d.path().join("root.xml");
    fs::write(
        &root,
        b"<ruleset><file>two.php</file><arg name='file-list' value='input.txt'/></ruleset>",
    )
    .unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    let state = settings::apply_plan(&plan, &[], d.path()).unwrap();
    assert_eq!(
        state.files,
        vec![
            d.path().join("one.php").canonicalize().unwrap(),
            d.path().join("two.php").canonicalize().unwrap()
        ]
    );
    let cli = settings::apply_plan(&plan, &[b"one.php".to_vec()], d.path()).unwrap();
    assert_eq!(
        cli.files,
        vec![d.path().join("one.php").canonicalize().unwrap(); 2]
    );
}

#[test]
fn passive_default_errors_are_conditional_on_prior_targets() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    fs::write(&root, b"<ruleset><file>--bogus</file></ruleset>").unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    assert!(
        matches!(settings::apply_plan(&plan,&[],d.path()),Err(settings::Error::Unknown(value)) if value==b"--bogus")
    );
    let selected = settings::apply_plan(&plan, &[b"one.php".to_vec()], d.path()).unwrap();
    assert_eq!(
        selected.files,
        vec![d.path().join("one.php").canonicalize().unwrap()]
    );
}

#[test]
fn strict_resolution_and_unimplemented_default_operations_fail_closed() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    for token in [
        "--config-delete=unsafe",
        "--runtime-set",
        "--config-show=Other",
        "-d",
    ] {
        fs::write(&root, format!("<ruleset><file>{token}</file></ruleset>")).unwrap();
        assert!(matches!(
            includes::plan(&root, Mode::Check, d.path(), d.path(), None),
            Err(includes::Error::Unsupported(_))
        ));
    }
    fs::write(
        &root,
        b"<ruleset><file phpcs-only='false' phpcbf-only='false'>one.php</file></ruleset>",
    )
    .unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        assert!(matches!(
            includes::resolve(&root, mode),
            Err(includes::Error::Unsupported(_))
        ));
    }
}
