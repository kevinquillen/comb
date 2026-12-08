use comb_config::ruleset::{Mode, includes, patterns::Value, properties::Key};
use std::fs;

#[test]
fn global_patterns_apply_after_rule_patterns_and_preserve_raw_values() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root,b"<ruleset><exclude-pattern type='relative'>  */vendor/*  </exclude-pattern><rule ref='Internal.NoCodeFound'><include-pattern>src/.*</include-pattern><exclude-pattern type=''>tests/*</exclude-pattern></rule></ruleset>").unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    assert!(plan.rule_settings.targets.is_empty());
    let patterns = &plan.rule_settings.patterns;
    assert_eq!(patterns.ignore.len(), 2);
    assert_eq!(
        patterns.ignore[0].key,
        Key::Bytes(b"Internal.NoCodeFound".to_vec())
    );
    let Value::Rule(rule) = &patterns.ignore[0].value else {
        panic!("expected rule patterns")
    };
    assert_eq!(rule[0].kind, b"");
    assert_eq!(
        patterns.ignore[1].key,
        Key::Bytes(b"  */vendor/*  ".to_vec())
    );
    let Value::Global(kind) = &patterns.ignore[1].value else {
        panic!("expected global type")
    };
    assert_eq!(kind.value, b"relative");
    assert_eq!(patterns.include.len(), 1);
}

#[test]
fn replacement_keeps_php_key_order_and_current_pattern_origin() {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("root.xml");
    fs::write(&root,b"<ruleset><rule ref='Internal.NoCodeFound'><exclude-pattern>1</exclude-pattern><exclude-pattern>01</exclude-pattern><exclude-pattern type='relative'>1</exclude-pattern></rule></ruleset>").unwrap();
    let plan = includes::plan(&root, Mode::Check, d.path(), d.path(), None).unwrap();
    let Value::Rule(patterns) = &plan.rule_settings.patterns.ignore[0].value else {
        panic!("expected rule map")
    };
    assert_eq!(patterns[0].key, Key::Integer(1));
    assert_eq!(patterns[1].key, Key::Bytes(b"01".to_vec()));
    assert_eq!(patterns[0].kind, b"relative");
    assert_eq!(
        patterns[0].origin,
        plan.resolution.documents[0].root.children[0].children[2].origin
    );
}

#[test]
fn global_scalar_collision_fails_without_mutating_previous_state() {
    use comb_config::ruleset::{
        parse,
        rules::{Error, Table},
    };
    use std::path::Path;
    let doc=parse(Path::new("root.xml"),b"<ruleset><exclude-pattern type='relative'>Internal.NoCodeFound</exclude-pattern><rule ref='Internal.NoCodeFound'><severity>2</severity><exclude-pattern>new</exclude-pattern></rule></ruleset>").unwrap();
    let mut table = Table::default();
    table
        .apply_global_patterns(&doc.root.children[..1], Mode::Check)
        .unwrap();
    let origin = doc.root.children[0].origin.clone();
    assert!(matches!(
        table.apply(&doc.root.children[1], &[], Mode::Check),
        Err(Error::Unsupported(_))
    ));
    assert!(table.targets.is_empty());
    assert!(table.patterns.include.is_empty());
    assert_eq!(table.patterns.ignore.len(), 1);
    let Value::Global(kind) = &table.patterns.ignore[0].value else {
        panic!("expected preserved global")
    };
    assert_eq!(kind.value, b"relative");
    assert_eq!(kind.origin, origin);
}

#[test]
fn malformed_pattern_batches_roll_back_instead_of_leaving_partial_metadata() {
    use comb_config::ruleset::{
        parse,
        rules::{Error, Table},
    };
    use std::path::Path;
    let mut doc=parse(Path::new("root.xml"),b"<ruleset><exclude-pattern>first</exclude-pattern><rule ref='Internal.NoCodeFound'><include-pattern>second</include-pattern><severity>2</severity></rule></ruleset>").unwrap();
    let mut table = Table::default();
    assert!(matches!(
        table.apply_global_patterns(&doc.root.children, Mode::Check),
        Err(Error::Unsupported(_))
    ));
    assert!(table.patterns.ignore.is_empty());
    let invalid_child = doc.root.children[1].children[1].clone();
    doc.root.children[1].children[0]
        .children
        .push(invalid_child);
    assert!(matches!(
        table.apply(&doc.root.children[1], &[], Mode::Check),
        Err(Error::Unsupported(_))
    ));
    assert!(table.targets.is_empty());
    assert!(table.patterns.include.is_empty());
}
