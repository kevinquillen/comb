use comb_config::ruleset::{
    Mode, includes, parse,
    rules::{MessageType, Table},
};
use std::{fs, path::Path};

#[test]
fn overrides_preserve_empty_messages_types_and_source_origins() {
    let doc = parse(Path::new("root.xml"), b"<ruleset><rule ref='Internal.NoCodeFound'><message></message><type>WaRnInG</type><severity>0</severity></rule></ruleset>").unwrap();
    let mut table = Table::default();
    table
        .apply(&doc.root.children[0], &[], Mode::Check)
        .unwrap();
    let target = &table.targets[0];
    assert_eq!(target.severity.as_ref().unwrap().value, 0);
    assert_eq!(
        target.message_type.as_ref().unwrap().value,
        MessageType::Warning
    );
    assert_eq!(target.message.as_ref().unwrap().value, b"");
    assert_eq!(
        target.message.as_ref().unwrap().origin,
        doc.root.children[0].children[0].origin
    );
}

#[test]
fn selecting_one_message_disables_other_codes_without_running_php() {
    let directory = tempfile::tempdir().unwrap();
    fs::create_dir_all(directory.path().join("vendor/Fixture/Sniffs/Category")).unwrap();
    fs::write(
        directory.path().join("vendor/Fixture/ruleset.xml"),
        b"<ruleset/>",
    )
    .unwrap();
    let sniff = directory
        .path()
        .join("vendor/Fixture/Sniffs/Category/OneSniff.php");
    fs::write(&sniff, b"INERT").unwrap();
    let root = directory.path().join("root.xml");
    fs::write(&root,b"<ruleset><rule ref='Fixture.Category.One.Message'><severity>3</severity></rule></ruleset>").unwrap();
    let plan = includes::plan(
        &root,
        Mode::Check,
        directory.path(),
        directory.path(),
        Some(directory.path().join("vendor").to_str().unwrap()),
    )
    .unwrap();
    assert_eq!(plan.sniffs, vec![sniff.canonicalize().unwrap()]);
    assert_eq!(
        plan.rule_settings.targets[0]
            .severity
            .as_ref()
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        plan.rule_settings.targets[1]
            .severity
            .as_ref()
            .unwrap()
            .value,
        3
    );
    assert_eq!(fs::read(sniff).unwrap(), b"INERT");
}

#[test]
fn invalid_type_rolls_back_severity_message_and_properties() {
    use comb_config::ruleset::rules::Error;
    let original = parse(Path::new("original.xml"), b"<ruleset><rule ref='Internal.NoCodeFound'><severity>4</severity><message>original</message><properties><property name='value' value='original'/></properties></rule></ruleset>").unwrap();
    let invalid = parse(Path::new("invalid.xml"), b"<ruleset><rule ref='Internal.NoCodeFound'><properties><property name='value' value='new'/></properties><message>new</message><severity>0</severity><type> WARNING </type></rule></ruleset>").unwrap();
    let mut table = Table::default();
    table
        .apply(&original.root.children[0], &[], Mode::Check)
        .unwrap();
    let origin = table.targets[0].severity.as_ref().unwrap().origin.clone();
    let error = table
        .apply(&invalid.root.children[0], &[], Mode::Check)
        .unwrap_err();
    assert!(matches!(error, Error::InvalidMessageType { .. }));
    assert_eq!(
        error.to_string(),
        "Message type \" warning \" for \"Internal.NoCodeFound\" is invalid; must be \"error\" or \"warning\"."
    );
    assert_eq!(table.targets.len(), 1);
    let target = &table.targets[0];
    assert_eq!(target.severity.as_ref().unwrap().value, 4);
    assert_eq!(target.severity.as_ref().unwrap().origin, origin);
    assert_eq!(target.message.as_ref().unwrap().value, b"original");
    assert_eq!(
        target.properties[0].value,
        comb_config::ruleset::properties::Value::Bytes(b"original".to_vec())
    );
    assert!(target.message_type.is_none());
}

#[test]
fn malformed_model_children_and_file_patterns_fail_explicitly() {
    use comb_config::ruleset::rules::Error;
    let mut doc = parse(Path::new("root.xml"), b"<ruleset><rule ref='Internal.NoCodeFound'><severity>1</severity></rule><rule ref='Internal.NoCodeFound'><exclude-pattern>*/ignored/*</exclude-pattern></rule></ruleset>").unwrap();
    let severity = doc.root.children[0].children[0].clone();
    doc.root.children[0].children[0].children.push(severity);
    let mut table = Table::default();
    for rule in &doc.root.children {
        assert!(matches!(
            table.apply(rule, &[], Mode::Check),
            Err(Error::Unsupported(_))
        ));
        assert!(table.targets.is_empty());
    }
}
