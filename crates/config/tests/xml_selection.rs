use comb_config::{
    persistent::Data,
    ruleset::{
        Mode, includes,
        settings::{self, Error, ExtensionKey, Settings},
    },
};
use std::fs;

#[test]
fn child_file_defaults_precede_parent_arguments_and_keep_origins() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset><arg name='report' value='json'/><arg name='encoding' value='UTF-8'/><rule ref='./child.xml'/></ruleset>").unwrap();
    fs::write(d.path().join("child.xml"), b"<ruleset><arg name='encoding' value='LATIN1'/><file>--report=PERFORMANCE</file><file>--encoding=ASCII</file></ruleset>").unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let plan = includes::plan(&root, mode, d.path(), d.path(), None).unwrap();
        assert!(plan.arguments[0].arguments.is_empty());
        assert_eq!(plan.arguments[0].file_defaults.len(), 2);
        assert_eq!(
            plan.arguments[0].file_defaults[0].token,
            b"--report=PERFORMANCE"
        );
        assert!(matches!(
            &plan.arguments[0].file_defaults[0].origin,
            comb_config::Origin::Ruleset { path, bytes, .. }
                if *path == d.path().join("child.xml").canonicalize().unwrap()
                    && fs::read(path).unwrap()[bytes.clone()].starts_with(b"<file>")
        ));
        let state = settings::apply_plan(&plan, &[], d.path()).unwrap();
        assert_eq!(state.encoding, b"ascii");
        assert_eq!(
            state.reports,
            [(ExtensionKey::Bytes(b"PERFORMANCE".to_vec()), None)]
        );
        assert!(state.track_time);
        assert!(state.files.is_empty());
    }
}

#[test]
fn xml_overrides_restored_defaults_but_preserves_cli_protection_and_sticky_timing() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(
        &root,
        b"<ruleset><arg name='report' value='json'/><arg name='encoding' value='UTF-8'/></ruleset>",
    )
    .unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    let mut data = Data::default();
    data.set(b"report_format", Some(b"PERFORMANCE")).unwrap();
    data.set(b"encoding", Some(b"ASCII")).unwrap();
    let initial = Settings::restore_selection(&data, &[]).unwrap();
    let state = settings::apply_plan_from(&plan, &initial).unwrap();
    assert_eq!(state.encoding, b"utf-8");
    assert_eq!(
        state.reports,
        [(ExtensionKey::Bytes(b"json".to_vec()), None)]
    );
    assert!(state.track_time);
    assert_eq!(initial.encoding, b"ascii");
    let protected = initial
        .apply(&[b"--encoding=".to_vec(), b"--report=".to_vec()], d.path())
        .unwrap();
    assert_eq!(
        settings::apply_plan_from(&plan, &protected).unwrap(),
        protected
    );
}

#[test]
fn missing_values_fail_transactionally_while_execution_options_remain_closed() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    let initial = Settings::default();
    for name in ["report", "encoding"] {
        fs::write(
            &root,
            format!("<ruleset><arg name='colors'/><arg name='{name}'/></ruleset>"),
        )
        .unwrap();
        let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
        assert!(
            matches!(settings::apply_plan_from(&plan, &initial), Err(Error::Unknown(token)) if token == format!("--{name}").as_bytes())
        );
        assert_eq!(initial, Settings::default());
    }
    for name in [
        "config-show",
        "config-delete",
        "config-set",
        "config-explain",
        "runtime-set",
    ] {
        fs::write(
            &root,
            format!("<ruleset><arg name='{name}' value='unsafe'/></ruleset>"),
        )
        .unwrap();
        assert!(matches!(
            includes::plan(&root, Mode::Check, d.path(), d.path(), None),
            Err(includes::Error::Unsupported(_))
        ));
        fs::write(
            &root,
            format!("<ruleset><file>--{name}=unsafe</file></ruleset>"),
        )
        .unwrap();
        assert!(matches!(
            includes::plan(&root, Mode::Check, d.path(), d.path(), None),
            Err(includes::Error::Unsupported(_))
        ));
    }
}
