use comb_config::ruleset::{Mode, includes};
use std::fs;

#[test]
fn own_sniffs_precede_references_and_repeated_visits_remain_ordered() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("Sniffs/Category")).unwrap();
    fs::create_dir_all(d.path().join("external/Fixture/Sniffs/Category")).unwrap();
    let own = d.path().join("Sniffs/Category/OwnSniff.php");
    let external = d
        .path()
        .join("external/Fixture/Sniffs/Category/OneSniff.php");
    fs::write(&own, b"inert").unwrap();
    fs::write(&external, b"inert").unwrap();
    fs::write(d.path().join("root.xml"), b"<ruleset><rule ref='./external/Fixture/ruleset.xml'/><rule ref='Fixture.Category.One'/></ruleset>").unwrap();
    fs::write(d.path().join("external/Fixture/ruleset.xml"), b"<ruleset/>").unwrap();
    let plan = includes::plan(
        &d.path().join("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        None,
    )
    .unwrap();
    assert_eq!(
        plan.sniffs,
        vec![
            own.canonicalize().unwrap(),
            external.canonicalize().unwrap()
        ]
    );
    assert_eq!(plan.resolution.documents.len(), 2);
    assert_eq!(plan.rules.len(), 2);
    assert!(plan.rules[1].new_sniffs.is_empty());
}

#[test]
fn lexical_paths_are_deduplicated_before_canonicalization() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("Sniffs/Category")).unwrap();
    let sniff = d.path().join("Sniffs/Category/OneSniff.php");
    fs::write(&sniff, b"inert").unwrap();
    fs::write(d.path().join("root.xml"), b"<ruleset><rule ref='Sniffs/Category/OneSniff.php'/><rule ref='./Sniffs/Category/OneSniff.php'/></ruleset>").unwrap();
    let plan = includes::plan(
        &d.path().join("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        None,
    )
    .unwrap();
    assert_eq!(
        plan.sniffs,
        vec![sniff.canonicalize().unwrap(), sniff.canonicalize().unwrap()]
    );
}

#[test]
fn unsupported_rule_semantics_and_executable_directives_never_return_a_plan() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("root.xml");
    for source in [
        "<ruleset><rule ref='Fixture.Category.One.Message'/></ruleset>",
        "<ruleset><rule ref='Internal.Tokenizer.Exception'/></ruleset>",
        "<ruleset><rule ref='Fixture'><exclude name='Other'/></rule></ruleset>",
        "<ruleset><arg name='bootstrap' value='unsafe.php'/></ruleset>",
        "<ruleset><autoload>unsafe.php</autoload></ruleset>",
    ] {
        fs::write(&path, source).unwrap();
        assert!(matches!(
            includes::plan(&path, Mode::Check, d.path(), d.path(), None),
            Err(includes::Error::Unsupported(_))
        ));
    }
    fs::write(
        &path,
        b"<ruleset><rule ref='Missing.Category.One'/></ruleset>",
    )
    .unwrap();
    assert!(matches!(
        includes::plan(&path, Mode::Check, d.path(), d.path(), None),
        Err(includes::Error::Reference(_))
    ));
}

#[test]
fn plan_visits_keep_source_origins_depth_and_cycle_protection() {
    use comb_config::Origin;
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root, b"<ruleset><rule ref='./child.xml'/></ruleset>").unwrap();
    fs::write(
        d.path().join("child.xml"),
        b"<ruleset><rule ref='./empty.xml'/></ruleset>",
    )
    .unwrap();
    fs::write(d.path().join("empty.xml"), b"<ruleset/>").unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    assert_eq!(
        plan.rules.iter().map(|rule| rule.depth).collect::<Vec<_>>(),
        vec![0, 2]
    );
    assert_eq!(plan.rules[0].reference, b"./child.xml");
    assert_eq!(plan.rules[1].reference, b"./empty.xml");
    for rule in &plan.rules {
        let Origin::Ruleset { path, bytes, .. } = &rule.origin else {
            panic!("expected ruleset source");
        };
        let source = fs::read(path).unwrap();
        assert!(source[bytes.clone()].starts_with(b"<rule "));
    }
    fs::write(
        d.path().join("child.xml"),
        b"<ruleset><rule ref='./root.xml'/></ruleset>",
    )
    .unwrap();
    assert!(matches!(
        includes::plan(&root, Mode::Check, d.path(), d.path(), None),
        Err(includes::Error::Cycle(_))
    ));
}
