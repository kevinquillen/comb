use comb_config::ruleset::{
    Mode, includes,
    settings::{self, Error, Settings},
};
use std::{fs, path::Path};

/// Create a catalog marker without supplying executable standard code.
fn marker(base: &Path, name: &str) {
    fs::create_dir_all(base.join(name)).unwrap();
    fs::write(base.join(name).join("ruleset.xml"), b"<ruleset/>").unwrap();
}

#[test]
fn sibling_batches_keep_their_own_installed_paths_instead_of_final_config() {
    let d = tempfile::tempdir().unwrap();
    marker(d.path(), "first/Style");
    marker(d.path(), "second/STYLE");
    let root = d.path().join("root.xml");
    fs::write(
        &root,
        b"<ruleset><rule ref='./first.xml'/><rule ref='./second.xml'/></ruleset>",
    )
    .unwrap();
    fs::write(d.path().join("first.xml"), b"<ruleset><config name='installed_paths' value='first'/><arg name='standard' value='style'/></ruleset>").unwrap();
    fs::write(d.path().join("second.xml"), b"<ruleset><config name='installed_paths' value='second'/><arg name='standard' value='style'/></ruleset>").unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let mut plan = includes::plan(&root, mode, d.path(), d.path(), None).unwrap();
        assert_eq!(
            plan.arguments[0]
                .standard_context
                .installed_paths
                .as_deref(),
            Some("first")
        );
        assert_eq!(
            plan.arguments[1]
                .standard_context
                .installed_paths
                .as_deref(),
            Some("second")
        );
        let last = plan.arguments.pop().unwrap();
        assert_eq!(
            settings::apply_plan(&plan, &[], d.path())
                .unwrap()
                .standards,
            [b"Style".to_vec()]
        );
        plan.arguments.push(last);
        assert_eq!(
            settings::apply_plan(&plan, &[], d.path())
                .unwrap()
                .standards,
            [b"STYLE".to_vec()]
        );
    }
}

#[test]
fn bare_roots_use_batch_cwd_while_dot_roots_use_installation() {
    let d = tempfile::tempdir().unwrap();
    marker(d.path(), "vendor/Style");
    marker(d.path(), "sub/vendor/STYLE");
    let root = d.path().join("root.xml");
    fs::write(
        d.path().join("sub/child.xml"),
        b"<ruleset><arg name='standard' value='style'/></ruleset>",
    )
    .unwrap();
    for (setting, expected) in [
        ("vendor", b"STYLE".as_slice()),
        ("./vendor", b"Style".as_slice()),
    ] {
        fs::write(&root, format!("<ruleset><config name='installed_paths' value='{setting}'/><rule ref='./sub/child.xml'/></ruleset>")).unwrap();
        let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
        assert_eq!(
            settings::apply_plan(&plan, &[], d.path())
                .unwrap()
                .standards,
            [expected.to_vec()]
        );
    }
}

#[test]
fn catalog_work_is_lazy_conditional_and_transactional() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(d.path().join("one.php"), b"INERT").unwrap();
    fs::write(&root, b"<ruleset><config name='installed_paths' value='phar://unsupported'/><file>--standard=style</file></ruleset>").unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    let initial = Settings::default()
        .apply(&[b"one.php".to_vec()], d.path())
        .unwrap();
    assert_eq!(settings::apply_plan_from(&plan, &initial).unwrap(), initial);
    assert!(matches!(
        settings::apply_plan(&plan, &[], d.path()),
        Err(Error::Unsupported(_))
    ));
    for (token, unknown) in [("--standard= ", false), ("--bogus", true)] {
        let later = if unknown { "style" } else { "" };
        fs::write(&root, format!("<ruleset><config name='installed_paths' value='phar://unsupported'/><file>{token}</file><file>--standard={later}</file></ruleset>")).unwrap();
        let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
        let result = settings::apply_plan(&plan, &[], d.path());
        if unknown {
            assert!(matches!(result, Err(Error::Unknown(v)) if v == b"--bogus"));
        } else {
            assert_eq!(result.unwrap().standards, Settings::default().standards);
        }
    }
    fs::write(
        &root,
        b"<ruleset><arg name='standard' value='style'/></ruleset>",
    )
    .unwrap();
    let mut plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    plan.arguments[0].standard_context.installation = "relative".into();
    assert!(matches!(
        settings::apply_plan_from(&plan, &initial),
        Err(Error::StandardCatalog(_))
    ));
    assert_eq!(initial.standards, Settings::default().standards);
    plan.arguments[0].standard_context.installation = d.path().to_path_buf();
    plan.arguments[0].standard_context.installed_paths = Some(",".repeat(100_000).into());
    assert!(matches!(
        settings::apply_plan_from(&plan, &initial),
        Err(Error::Limit)
    ));
}
