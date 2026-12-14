use comb_config::{
    persistent::Data,
    ruleset::{
        Mode,
        catalog::{NativeSniff, SniffTarget},
        properties::Value,
    },
    startup,
};
use std::fs;

/// Metadata-only installed standards must not require fabricated PHP sniff files.
fn fixture(xml: &[u8]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("src/Standards/Generic")).unwrap();
    fs::write(
        d.path().join("src/Standards/Generic/ruleset.xml"),
        b"<ruleset name='Generic'/>",
    )
    .unwrap();
    fs::write(d.path().join("phpcs.xml"), xml).unwrap();
    d
}

#[test]
fn native_startup_shares_nested_xml_property_precedence_and_settings() {
    let d = fixture(b"<ruleset name='Project'><rule ref='./nested.xml'><properties><property name='eolChar' value='\\r\\n'/></properties></rule><arg value='q'/><arg name='report' value='json'/></ruleset>");
    fs::write(d.path().join("nested.xml"), b"<ruleset><rule ref='Generic.Files.LineEndings'><properties><property name='eolChar' value='\\n'/></properties></rule><rule ref='Generic.Files.LineEndings'/></ruleset>").unwrap();
    let initial = startup::initialize(&[], d.path(), d.path(), &Data::default()).unwrap();
    assert!(startup::load(&initial, Mode::Check, d.path(), d.path()).is_err());
    let loaded = startup::load_native(&initial, Mode::Check, d.path(), d.path()).unwrap();
    assert_eq!(loaded.selected.name, b"Project");
    assert_eq!(
        loaded.selected.plan.sniffs,
        [SniffTarget::Native(NativeSniff::LineEndings)]
    );
    assert_eq!(loaded.selected.plan.resolution.documents.len(), 2);
    let property = &loaded.selected.plan.rule_settings.targets[0].properties[0];
    assert_eq!(property.value, Value::Bytes(b"\\r\\n".to_vec()));
    let expected = d.path().join("phpcs.xml").canonicalize().unwrap();
    assert!(
        matches!(&property.origin, comb_config::Origin::Ruleset { path, .. } if path == &expected)
    );
    assert!(!d.path().join("src/Standards/Generic/Sniffs").exists());
}

#[test]
fn native_catalog_rejects_incomplete_bundled_standards_and_categories() {
    for reference in [
        "Generic",
        "Generic.Files",
        "Generic.Files.Unknown",
        "Generic.Files.LineEndings.InvalidEOLChar",
    ] {
        let d = fixture(format!("<ruleset><rule ref='{reference}'/></ruleset>").as_bytes());
        let initial = startup::initialize(&[], d.path(), d.path(), &Data::default()).unwrap();
        assert!(
            startup::load_native(&initial, Mode::Check, d.path(), d.path()).is_err(),
            "{reference}"
        );
    }
}

#[test]
fn physical_sniffs_remain_distinct_from_compiled_symbols() {
    let d = fixture(b"<ruleset><rule ref='Generic.Files.LineEndings'/></ruleset>");
    let sniff = d
        .path()
        .join("src/Standards/Generic/Sniffs/Files/LineEndingsSniff.php");
    fs::create_dir_all(sniff.parent().unwrap()).unwrap();
    fs::write(&sniff, b"not executable PHP").unwrap();
    let initial = startup::initialize(&[], d.path(), d.path(), &Data::default()).unwrap();
    let loaded = startup::load_native(&initial, Mode::Check, d.path(), d.path()).unwrap();
    assert_eq!(
        loaded.selected.plan.sniffs,
        [SniffTarget::PhpFile(sniff.canonicalize().unwrap())]
    );
    assert_eq!(fs::read(sniff).unwrap(), b"not executable PHP");
}

#[test]
fn native_exclusions_and_registration_snapshot_use_the_shared_plan() {
    let d = fixture(b"<ruleset><rule ref='Generic.Files.LineEndings'><exclude name='Generic.Files.LineEndings'/></rule></ruleset>");
    let initial = startup::initialize(
        &[b"--sniffs=Generic.Files.LineEndings".to_vec()],
        d.path(),
        d.path(),
        &Data::default(),
    )
    .unwrap();
    let loaded = startup::load_native(&initial, Mode::Check, d.path(), d.path()).unwrap();
    assert!(loaded.selected.plan.sniffs.is_empty());
    assert_eq!(
        loaded.registration.restrictions,
        [b"generic\\sniffs\\files\\lineendingssniff".to_vec()]
    );
}

#[cfg(unix)]
#[test]
fn installation_symlinks_do_not_turn_bundled_standards_into_empty_native_plans() {
    let d = fixture(b"<ruleset><rule ref='Generic'/></ruleset>");
    let alias = d.path().join("installation-alias");
    std::os::unix::fs::symlink(d.path(), &alias).unwrap();
    let initial = startup::initialize(&[], d.path(), &alias, &Data::default()).unwrap();
    assert!(startup::load_native(&initial, Mode::Check, &alias, d.path()).is_err());
}

#[cfg(unix)]
#[test]
fn native_property_origins_use_physical_xml_paths_through_a_project_symlink() {
    let d = fixture(b"<ruleset><rule ref='Generic.Files.LineEndings'><properties><property name='eolChar' value='\\r\\n'/></properties></rule></ruleset>");
    let alias_dir = tempfile::tempdir().unwrap();
    let alias = alias_dir.path().join("project");
    std::os::unix::fs::symlink(d.path(), &alias).unwrap();
    let initial = startup::initialize(&[], &alias, d.path(), &Data::default()).unwrap();
    let loaded = startup::load_native(&initial, Mode::Check, d.path(), &alias).unwrap();
    let expected = alias.join("phpcs.xml").canonicalize().unwrap();
    assert_ne!(alias.join("phpcs.xml"), expected);
    let property = &loaded.selected.plan.rule_settings.targets[0].properties[0];
    assert!(
        matches!(&property.origin, comb_config::Origin::Ruleset { path, .. } if path == &expected)
    );
}
