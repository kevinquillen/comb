use comb_config::ruleset::{Mode, includes};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Create two inert sniff paths and the XML required for named lookup.
fn fixture(root: &Path) -> Vec<PathBuf> {
    let directory = root.join("vendor/Fixture/Sniffs/Category");
    fs::create_dir_all(&directory).unwrap();
    fs::write(root.join("vendor/Fixture/ruleset.xml"), b"<ruleset/>").unwrap();
    ["One", "Two"]
        .iter()
        .map(|name| {
            let path = directory.join(format!("{name}Sniff.php"));
            fs::write(&path, b"INERT").unwrap();
            path.canonicalize().unwrap()
        })
        .collect()
}

#[test]
fn sniff_exclusions_filter_final_files_without_erasing_expansion_or_metadata() {
    let d = tempfile::tempdir().unwrap();
    let files = fixture(d.path());
    let root = d.path().join("root.xml");
    fs::write(&root,b"<ruleset><rule ref='Fixture.Category'><exclude name='Fixture.Category.One'/><severity>2</severity></rule><rule ref='Fixture.Category.One'/></ruleset>").unwrap();
    let plan = includes::plan(
        &root,
        Mode::Check,
        d.path(),
        d.path(),
        Some(d.path().join("vendor").to_str().unwrap()),
    )
    .unwrap();
    assert_eq!(plan.sniffs, vec![files[1].clone()]);
    assert_eq!(plan.rules[0].expanded.len(), 2);
    assert!(plan.rules[1].new_sniffs.is_empty());
    assert_eq!(plan.rule_settings.targets.len(), 3);
    assert!(files.iter().all(|p| fs::read(p).unwrap() == b"INERT"));
}

#[test]
fn message_exclusions_set_zero_and_later_includes_can_reenable_the_message() {
    let d = tempfile::tempdir().unwrap();
    fixture(d.path());
    let root = d.path().join("root.xml");
    fs::write(&root,b"<ruleset><rule ref='Fixture.Category.One'><severity>0</severity><exclude name='Fixture.Category.One.Message'/></rule><rule ref='Fixture.Category.One.Message'/></ruleset>").unwrap();
    let plan = includes::plan(
        &root,
        Mode::Check,
        d.path(),
        d.path(),
        Some(d.path().join("vendor").to_str().unwrap()),
    )
    .unwrap();
    assert_eq!(plan.sniffs.len(), 1);
    assert_eq!(
        plan.rule_settings.targets[0]
            .severity
            .as_ref()
            .unwrap()
            .value,
        5
    );
    assert_eq!(
        plan.rule_settings.targets[1]
            .severity
            .as_ref()
            .unwrap()
            .value,
        0
    );
}

#[test]
fn exclusions_preserve_source_directives_and_message_origins() {
    use comb_config::{
        Origin,
        ruleset::{Kind, properties::Key},
    };
    let d = tempfile::tempdir().unwrap();
    fixture(d.path());
    let root = d.path().join("root.xml");
    fs::write(&root,b"<ruleset><rule ref='Fixture.Category.One'><exclude name='Fixture.Category.One.Message'/></rule></ruleset>").unwrap();
    let plan = includes::plan(
        &root,
        Mode::Check,
        d.path(),
        d.path(),
        Some(d.path().join("vendor").to_str().unwrap()),
    )
    .unwrap();
    let exclusion = &plan.resolution.documents[0].root.children[0].children[0];
    assert_eq!(exclusion.kind, Kind::Exclude);
    assert_eq!(
        plan.rule_settings.targets[0].code,
        Key::Bytes(b"Fixture.Category.One.Message".to_vec())
    );
    let severity = plan.rule_settings.targets[0].severity.as_ref().unwrap();
    assert_eq!(severity.value, 0);
    assert_eq!(severity.origin, exclusion.origin);
    let Origin::Ruleset { path, bytes, .. } = &severity.origin else {
        panic!("expected XML origin")
    };
    assert!(fs::read(path).unwrap()[bytes.clone()].starts_with(b"<exclude "));
    let mut table = comb_config::ruleset::rules::Table::default();
    assert!(
        table
            .apply(
                &plan.resolution.documents[0].root.children[0],
                &[],
                Mode::Check
            )
            .is_err()
    );
    assert!(table.targets.is_empty());
}

#[test]
fn invalid_exclusions_and_recursive_or_executable_rulesets_return_no_plan() {
    let d = tempfile::tempdir().unwrap();
    fixture(d.path());
    let root = d.path().join("root.xml");
    let paths = d.path().join("vendor");
    for (name, expected) in [
        ("", "Referenced sniff \"\" does not exist."),
        (
            "NotInstalled.Category.Nope",
            "Referenced sniff \"NotInstalled.Category.Nope\" does not exist.",
        ),
    ] {
        fs::write(&root,format!("<ruleset><rule ref='Fixture.Category.One'><exclude name='{name}'/></rule></ruleset>")).unwrap();
        let error = includes::plan(
            &root,
            Mode::Check,
            d.path(),
            d.path(),
            Some(paths.to_str().unwrap()),
        )
        .unwrap_err();
        assert!(matches!(error, includes::Error::Reference(_)));
        assert_eq!(error.to_string(), expected);
    }
    fs::write(
        &root,
        b"<ruleset><rule ref='Internal.NoCodeFound'><exclude name='./root.xml'/></rule></ruleset>",
    )
    .unwrap();
    assert!(matches!(
        includes::plan(
            &root,
            Mode::Check,
            d.path(),
            d.path(),
            Some(paths.to_str().unwrap())
        ),
        Err(includes::Error::Cycle(_))
    ));
    fs::write(&root,b"<ruleset><rule ref='Internal.NoCodeFound'><exclude name='./unsafe.xml'/></rule></ruleset>").unwrap();
    fs::write(
        d.path().join("unsafe.xml"),
        b"<ruleset><autoload>untrusted.php</autoload></ruleset>",
    )
    .unwrap();
    assert!(matches!(
        includes::plan(
            &root,
            Mode::Check,
            d.path(),
            d.path(),
            Some(paths.to_str().unwrap())
        ),
        Err(includes::Error::Unsupported(_))
    ));
}
