use comb_config::ruleset::{
    Mode, includes,
    properties::{Scope, Value},
};
use std::fs;

#[test]
fn scalar_properties_keep_numeric_strings_and_type_boolean_values() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("external/Fixture/Sniffs/Category")).unwrap();
    fs::write(
        d.path()
            .join("external/Fixture/Sniffs/Category/OneSniff.php"),
        b"inert",
    )
    .unwrap();
    fs::write(d.path().join("root.xml"),b"<ruleset><rule ref='./external/Fixture/Sniffs/Category/OneSniff.php'><properties><property name='numeric' value=' 42 '/><property name='enabled' value=' TrUe '/></properties></rule></ruleset>").unwrap();
    let plan = includes::plan(
        &d.path().join("root.xml"),
        Mode::Check,
        d.path(),
        d.path(),
        None,
    )
    .unwrap();
    let props = &plan.rule_settings.targets[0].properties;
    assert_eq!(props[0].value, Value::Bytes(b"42".to_vec()));
    assert_eq!(props[1].value, Value::Boolean(true));
    assert_eq!(props[0].scope, Scope::Sniff);
}

#[test]
fn array_extension_retains_order_keys_and_earlier_extend_policy() {
    use comb_config::ruleset::{
        parse,
        properties::{Key, Table},
    };
    let d=parse(std::path::Path::new("root.xml"),b"<ruleset><rule ref='Fixture.Category.One'><properties><property name='items' type='array'><element key='-5' value='first'/></property><property name='items' type='array' extend='true'><element value='second'/></property></properties></rule></ruleset>").unwrap();
    let mut table = Table::default();
    table.apply(&d.root.children[0], &[], Mode::Check).unwrap();
    let prop = &table.targets[0].properties[0];
    let Value::Array(array) = &prop.value else {
        panic!("expected array");
    };
    assert_eq!(array.entries()[0].0, Key::Integer(-5));
    assert_eq!(array.entries()[1].0, Key::Integer(-4));
    assert_eq!(prop.extend, Some(false));
}

#[test]
fn failed_array_append_keeps_prior_table_and_origin() {
    use comb_config::ruleset::{
        parse,
        properties::{Error, Key, Table},
    };
    use std::path::Path;
    let original = parse(Path::new("original.xml"), b"<ruleset><rule ref='Fixture.Category.One'><properties><property name='items' type='array'><element key='9223372036854775807' value='max'/></property></properties></rule></ruleset>").unwrap();
    let invalid = parse(Path::new("invalid.xml"), b"<ruleset><rule ref='Fixture.Category.One'><properties><property name='another' value='temporary'/><property name='items' type='array' extend='true'><element value='overflow'/></property></properties></rule></ruleset>").unwrap();
    let mut table = Table::default();
    table
        .apply(&original.root.children[0], &[], Mode::Check)
        .unwrap();
    let origin = table.targets[0].properties[0].origin.clone();
    assert!(matches!(
        table.apply(&invalid.root.children[0], &[], Mode::Check),
        Err(Error::AppendOverflow)
    ));
    assert_eq!(table.targets.len(), 1);
    assert_eq!(table.targets[0].properties.len(), 1);
    assert_eq!(
        table.targets[0].properties[0].name,
        Key::Bytes(b"items".to_vec())
    );
    assert_eq!(table.targets[0].properties[0].origin, origin);
}

#[test]
fn unsupported_binding_and_mixed_extension_fail_closed() {
    use comb_config::ruleset::{
        parse,
        properties::{Error, Table},
    };
    use std::path::Path;
    let doc = parse(Path::new("root.xml"), b"<ruleset><rule ref='Fixture.Category.One'><properties><property name='items' value='scalar'/><property name='items' type='array' extend='true'><element value='item'/></property></properties></rule><rule ref='Fixture.Category.One'><properties><property name='items[]' value='item'/></properties></rule><rule ref='Fixture.Category.One'><include-pattern>unsupported</include-pattern></rule></ruleset>").unwrap();
    let mut table = Table::default();
    assert!(matches!(
        table.apply(&doc.root.children[0], &[], Mode::Check),
        Err(Error::MixedExtension)
    ));
    assert!(matches!(
        table.apply(&doc.root.children[1], &[], Mode::Check),
        Err(Error::Unsupported(_))
    ));
    assert!(matches!(
        table.apply(&doc.root.children[2], &[], Mode::Check),
        Err(Error::Unsupported(_))
    ));
    assert!(table.targets.is_empty());
}

#[test]
fn scalar_trimming_keeps_form_feed_and_non_ascii_bytes() {
    use comb_config::ruleset::properties::{Key, Value};
    for (source, expected) in [
        (b"\0\x0b true \r\n".as_slice(), Value::Boolean(true)),
        (
            b"\x0cfalse\x0c".as_slice(),
            Value::Bytes(b"\x0cfalse\x0c".to_vec()),
        ),
        (b" \xff ".as_slice(), Value::Bytes(vec![0xff])),
    ] {
        let mut doc = comb_config::ruleset::parse(std::path::Path::new("root.xml"), b"<ruleset><rule ref='Fixture.Category.One'><properties><property name='value' value='placeholder'/></properties></rule></ruleset>").unwrap();
        doc.root.children[0].children[0].children[0]
            .settings
            .iter_mut()
            .find(|s| s.name == comb_config::ruleset::SettingName::Value)
            .unwrap()
            .value
            .decoded = source.to_vec();
        let mut table = comb_config::ruleset::properties::Table::default();
        table
            .apply(&doc.root.children[0], &[], Mode::Check)
            .unwrap();
        assert_eq!(table.targets[0].properties[0].value, expected);
    }
    assert_eq!(
        Key::from_bytes(b"-9223372036854775808"),
        Key::Integer(i64::MIN)
    );
    assert_eq!(
        Key::from_bytes(b"-9223372036854775809"),
        Key::Bytes(b"-9223372036854775809".to_vec())
    );
}
