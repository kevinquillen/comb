use std::path::Path;

use comb_config::{
    Origin,
    ruleset::{self, ErrorKind, Kind, Mode, PropertyForm, SettingName},
};

/// Bound qualified roots expose ordinary children while prefixed subtrees stay inert.
#[test]
fn qualified_elements_preserve_source_and_do_not_become_settings() {
    let source = br#"<m:ruleset xmlns:m="urn:metadata"><m:custom arbitrary="x&amp;y"><unknown z="1"><rule ref="Missing"/></unknown></m:custom><rule ref="A"/></m:ruleset>"#;
    let document = ruleset::parse(Path::new("rules.xml"), source).unwrap();
    assert_eq!(document.root.kind, Kind::Ruleset);
    assert_eq!(document.root.xml_name, b"m:ruleset");
    assert_eq!(document.root.children.len(), 2);
    let metadata = &document.root.children[0];
    assert_eq!(metadata.kind, Kind::NamespaceMetadata);
    assert_eq!(metadata.xml_name, b"m:custom");
    assert!(metadata.settings.is_empty());
    assert_eq!(metadata.namespace_attributes[0].name, b"arbitrary");
    assert_eq!(metadata.namespace_attributes[0].value.decoded, b"x&y");
    assert_eq!(
        document.lexical(&metadata.namespace_attributes[0].value),
        Some(b"x&amp;y".as_slice())
    );
    assert_eq!(metadata.children[0].kind, Kind::NamespaceMetadata);
    assert_eq!(metadata.children[0].xml_name, b"unknown");
    assert_eq!(
        metadata.children[0].children[0].kind,
        Kind::NamespaceMetadata
    );
    assert_eq!(document.root.semantic_children().count(), 1);
    assert_eq!(metadata.semantic_children().count(), 0);
    let Origin::Ruleset { bytes, .. } = &metadata.origin else {
        panic!("missing origin")
    };
    assert_eq!(&source[bytes.clone()], br#"<m:custom arbitrary="x&amp;y"><unknown z="1"><rule ref="Missing"/></unknown></m:custom>"#);
    assert_eq!(
        document.root.children[1]
            .setting(SettingName::Reference)
            .unwrap()
            .decoded,
        b"A"
    );
    assert_eq!(document.source, source);
}

/// Unicode-qualified metadata keeps exact byte names, values and lexical ranges.
#[test]
fn unicode_namespace_metadata_retains_names_and_unqualified_lookup() {
    let source = "<ruleset xmlns:规则=\"urn:metadata\" 规则:名称=\"hidden&amp;value\" name=\"visible\"><rule 规则:ref=\"hidden\" ref=\"A\"/></ruleset>";
    let document = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap();
    assert_eq!(
        document.root.namespace_attributes[0].name,
        "xmlns:规则".as_bytes()
    );
    let metadata = &document.root.namespace_attributes[1];
    assert_eq!(metadata.name, "规则:名称".as_bytes());
    assert_eq!(metadata.value.decoded, b"hidden&value");
    assert_eq!(
        document.lexical(&metadata.value),
        Some(b"hidden&amp;value".as_slice())
    );
    assert_eq!(
        document.root.setting(SettingName::Name).unwrap().decoded,
        b"visible"
    );
    assert_eq!(
        document.root.children[0]
            .setting(SettingName::Reference)
            .unwrap()
            .decoded,
        b"A"
    );
    assert_eq!(document.source, source.as_bytes());
}

#[test]
fn ordered_directives_preserve_duplicates_source_and_relative_base() {
    let source = br#"<ruleset name='A &amp; B'><rule ref='./one.xml'/><arg name='colors'/><rule ref='./one.xml'/></ruleset>"#;
    let document = ruleset::parse(Path::new("config/phpcs.xml"), source).unwrap();
    assert_eq!(document.source, source);
    assert_eq!(
        document
            .root
            .children
            .iter()
            .map(|node| node.kind)
            .collect::<Vec<_>>(),
        [Kind::Rule, Kind::Argument, Kind::Rule]
    );
    let name = document.root.setting(SettingName::Name).unwrap();
    assert_eq!(name.decoded, b"A & B");
    assert_eq!(document.lexical(name), Some(b"A &amp; B".as_slice()));
    let reference = document.root.children[0]
        .setting(SettingName::Reference)
        .unwrap();
    assert_eq!(reference.decoded, b"./one.xml");
    let Origin::Ruleset {
        path,
        relative_base,
        bytes,
    } = &reference.origin
    else {
        panic!("missing ruleset origin")
    };
    assert_eq!(path, Path::new("config/phpcs.xml"));
    assert_eq!(relative_base, Path::new("config"));
    assert_eq!(&source[bytes.clone()], b"./one.xml");
}

#[test]
fn property_shapes_retain_missing_empty_legacy_and_duplicate_array_keys() {
    let document=ruleset::parse(Path::new("rules.xml"),br#"<ruleset><rule><properties><property/><property value=''/><property type='array' value='a,b' extend='true'><element key='10' value='x'/><element value='y'/><element key='10' value='z'/></property><property type='Array'/></properties></rule></ruleset>"#).unwrap();
    let properties = &document.root.children[0].children[0].children;
    assert!(properties[0].setting(SettingName::Value).is_none());
    assert_eq!(
        properties[1].setting(SettingName::Value).unwrap().decoded,
        b""
    );
    assert_eq!(properties[2].property_form(), Some(PropertyForm::Array));
    assert_eq!(
        properties[2].setting(SettingName::Value).unwrap().decoded,
        b"a,b"
    );
    assert_eq!(properties[2].children.len(), 3);
    assert!(
        properties[2].children[1]
            .setting(SettingName::Key)
            .is_none()
    );
    assert_eq!(
        properties[2].children[2]
            .setting(SettingName::Key)
            .unwrap()
            .decoded,
        b"10"
    );
    assert_eq!(properties[3].property_form(), Some(PropertyForm::Scalar));
}

#[test]
fn mode_flags_are_exact_and_do_not_inherit_from_parents() {
    for (flags, check, fix) in [
        ("", true, true),
        ("phpcs-only='true'", true, false),
        ("phpcbf-only='true'", false, true),
        ("phpcs-only='TRUE'", false, false),
        ("phpcs-only='1'", false, false),
        ("phpcs-only='true' phpcbf-only='true'", true, true),
    ] {
        let source = format!("<ruleset><rule {flags}><severity>0</severity></rule></ruleset>");
        let document = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap();
        let rule = &document.root.children[0];
        assert_eq!(rule.applies_to(Mode::Check), check);
        assert_eq!(rule.applies_to(Mode::Fix), fix);
        assert!(rule.children[0].applies_to(Mode::Check));
        assert!(rule.children[0].applies_to(Mode::Fix));
    }
}

#[test]
fn decoded_values_follow_xml_rules_without_losing_original_bytes() {
    let source=b"<ruleset name='a\r\nb\tc&#10;d'><description>a\r\nb<!--x--><![CDATA[<&>]]>&amp;&#xE9;</description></ruleset>";
    let document = ruleset::parse(Path::new("rules.xml"), source).unwrap();
    assert_eq!(
        document.root.setting(SettingName::Name).unwrap().decoded,
        b"a b c\nd"
    );
    let text = &document.root.children[0].text;
    assert_eq!(text.decoded, "a\nb<&>&é".as_bytes());
    assert_eq!(
        document.lexical(text),
        Some(b"a\r\nb<!--x--><![CDATA[<&>]]>&amp;&#xE9;".as_slice())
    );
    assert_eq!(document.source, source);
}

#[test]
fn malformed_and_unsupported_features_fail_explicitly() {
    for source in [
        b"".as_slice(),
        b"<ruleset>",
        b"<ruleset/><ruleset/>",
        b"<ruleset a=bad/>",
        b"<ruleset>&undefined;</ruleset>",
        b"<ruleset>\0</ruleset>",
        b"<ruleset>\xff</ruleset>",
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .kind,
            ErrorKind::Malformed
        );
    }
    for source in [
        b"<!DOCTYPE ruleset SYSTEM 'file:///must-not-read'><ruleset/>".as_slice(),
        b"<!DOCTYPE ruleset [<!ENTITY x 'internal'>]><ruleset>&x;</ruleset>",
        b"<ruleset><unknown/></ruleset>",
        b"<ruleset unexpected='x'/>",
        b"<?xml version='1.0' encoding='ISO-8859-1'?><ruleset/>",
        b"<p:ruleset/>",
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );
    }
}

#[test]
fn declarations_reject_unknown_settings_invalid_order_and_standalone_values() {
    for source in [
        "<?xml version='1.0' standalone='maybe'?><ruleset/>",
        "<?xml version='1.0' extra='x'?><ruleset/>",
        "<?xml version='1.0' standalone='yes' encoding='UTF-8'?><ruleset/>",
        "<?xml version='1.0' version='1.0'?><ruleset/>",
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source.as_bytes())
                .unwrap_err()
                .kind,
            ErrorKind::Malformed
        );
    }
}

#[test]
fn unmodeled_processing_instructions_fail_closed() {
    for source in [
        "<?xml-stylesheet href='must-not-load.xsl'?><ruleset/>",
        "<ruleset><?php must_not_execute(); ?></ruleset>",
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source.as_bytes())
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );
    }
}

#[test]
fn truncated_utf8_and_markup_return_errors_with_bounded_offsets() {
    let source="<?xml version='1.0'?><ruleset name='café'><description><![CDATA[<&>]]>&amp;</description></ruleset>".as_bytes();
    for end in 0..source.len() {
        let error = ruleset::parse(Path::new("rules.xml"), &source[..end]).unwrap_err();
        assert!(error.offset <= end, "prefix {end}: {error}");
    }
}

#[test]
fn oversized_deep_and_many_node_inputs_fail_with_explicit_resource_limits() {
    for source in [
        vec![b' '; 8 * 1024 * 1024 + 1],
        format!("{}{}", "<ruleset>".repeat(129), "</ruleset>".repeat(129)).into_bytes(),
        format!("<ruleset>{}</ruleset>", "<arg/>".repeat(100_000)).into_bytes(),
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), &source)
                .unwrap_err()
                .kind,
            ErrorKind::ResourceLimit
        );
    }
}

#[test]
fn document_start_diagnostics_keep_libxml_positions_and_unmapped_errors_distinct() {
    for (source, line, column, detail) in [
        ("", 1, 1, "Document is empty"),
        ("\r", 1, 2, "Start tag expected, '<' not found"),
        ("\r\r\ntext", 2, 1, "Start tag expected, '<' not found"),
        ("\u{feff}", 1, 1, "Start tag expected, '<' not found"),
        ("\u{feff} \t", 1, 3, "Start tag expected, '<' not found"),
    ] {
        let failure = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::Malformed);
        assert_eq!(failure.phpcs_message(b"\r\n").unwrap(), format!("ERROR: Ruleset rules.xml is not valid\r\n- On line {line}, column {column}: {detail}").as_bytes());
    }
    for source in [
        b"<ruleset><rule></p:rule>".as_slice(),
        b"<?xml version='1.0' encoding='ISO-8859-1'?><ruleset/>",
        b"<!DOCTYPE ruleset SYSTEM 'file:///must-not-read'><ruleset/>",
        b"\xfftext",
        b"text\0",
    ] {
        assert!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .phpcs_message(b"\n")
                .is_none()
        );
    }
}

#[cfg(unix)]
#[test]
fn mapped_xml_diagnostics_preserve_invalid_utf8_path_bytes() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let path = PathBuf::from(OsString::from_vec(b"rules\xff.xml".to_vec()));
    let failure = ruleset::parse(&path, b"").unwrap_err();
    assert_eq!(
        failure.phpcs_message(b"\n").unwrap(),
        b"ERROR: Ruleset rules\xff.xml is not valid\n- On line 1, column 1: Document is empty"
    );
}

#[test]
fn malformed_tag_diagnostics_preserve_recovery_order_and_eof_behavior() {
    for (source, expected) in [
        (
            "<ruleset><rule>",
            "- On line 1, column 16: Premature end of data in tag rule line 1",
        ),
        (
            "<ruleset><rule></ruleset>",
            "- On line 1, column 26: Opening and ending tag mismatch: rule line 1 and ruleset",
        ),
        (
            "<ruleset><rule></properties></rule>",
            "- On line 1, column 29: Opening and ending tag mismatch: rule line 1 and properties\n- On line 1, column 36: Opening and ending tag mismatch: ruleset line 1 and rule",
        ),
        (
            "<ruleset/>\n<ruleset/>",
            "- On line 2, column 1: Extra content at the end of the document",
        ),
    ] {
        let failure = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::Malformed);
        assert_eq!(
            failure.phpcs_message(b"\r\n").unwrap(),
            format!("ERROR: Ruleset rules.xml is not valid\r\n{expected}").as_bytes()
        );
    }
}

/// Qualified mismatch detail uses local opening names and preserves raw columns.
#[test]
fn qualified_tag_diagnostics_preserve_libxml_names_and_columns() {
    for (source, detail) in [
        (
            "<ruleset xmlns:m=\"urn:m\"><m:rule></m:arg></ruleset>",
            "- On line 1, column 42: Opening and ending tag mismatch: rule line 1 and arg",
        ),
        (
            "<ruleset xmlns:m=\"urn:m\"><rule></m:rule></ruleset>",
            "- On line 1, column 41: Opening and ending tag mismatch: rule line 1 and m:rule",
        ),
        (
            "<m:ruleset xmlns:m=\"urn:m\"><rule></rule>",
            "- On line 1, column 41: Premature end of data in tag ruleset line 1",
        ),
        (
            "<ruleset xmlns:规则=\"urn:m\"><规则:名称></规则:属性></ruleset>",
            "- On line 1, column 42: Opening and ending tag mismatch: 名称 line 1 and 属性",
        ),
    ] {
        let failure = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::Malformed);
        assert_eq!(
            failure.phpcs_message(b"\r\n").unwrap(),
            format!("ERROR: Ruleset rules.xml is not valid\r\n{detail}").as_bytes()
        );
    }
}

/// Common hierarchical namespace URIs do not obscure an exact tag diagnostic.
#[test]
fn hierarchical_namespace_uri_retains_exact_tag_diagnostics() {
    let source = br#"<ruleset xmlns:m="http://example.invalid/schema"><m:rule></m:arg></ruleset>"#;
    let failure = ruleset::parse(Path::new("rules.xml"), source).unwrap_err();
    assert_eq!(failure.phpcs_message(b"\n").unwrap(), b"ERROR: Ruleset rules.xml is not valid\n- On line 1, column 66: Opening and ending tag mismatch: rule line 1 and arg");
}

/// Adjacent quoted attributes require XML whitespace, including inert metadata.
#[test]
fn xml_attributes_require_whitespace_separators() {
    for source in [
        br#"<ruleset name="x"namespace="y"/>"#.as_slice(),
        br#"<ruleset xmlns:m="urn:m"><m:custom a="x"b="y"/></ruleset>"#,
        br#"<ruleset xmlns:m="urn:m"><m:custom m:a="x"m:b="y"/></ruleset>"#,
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .kind,
            ErrorKind::Malformed
        );
    }
}

/// Prior duplicates appear between the fatal construct and its unfinished-tag detail.
#[test]
fn namespace_attribute_cascades_preserve_duplicate_order() {
    let source = br#"<ruleset xmlns:m="urn:m"><m:custom a="x" a="y" b=no/></ruleset>"#;
    let failure = ruleset::parse(Path::new("rules.xml"), source).unwrap_err();
    assert_eq!(failure.phpcs_message(b"\n").unwrap(), b"ERROR: Ruleset rules.xml is not valid\n- On line 1, column 50: AttValue: \" or ' expected\n- On line 1, column 50: attributes construct error\n- On line 1, column 50: Attribute a redefined\n- On line 1, column 50: Couldn't find end of Start Tag custom line 1");
}

/// Completed declarations remain visible when later attributes or tags end abruptly.
#[test]
fn namespace_declarations_and_incomplete_tags_keep_exact_diagnostics() {
    for (source, detail) in [
        (
            "<m:ruleset xmlns:m=\"urn:m\" name=no/>",
            "- On line 1, column 33: AttValue: \" or ' expected\n- On line 1, column 33: attributes construct error\n- On line 1, column 33: Couldn't find end of Start Tag ruleset line 1",
        ),
        (
            "<ruleset xmlns:m=\"urn:m\"><m:custom",
            "- On line 1, column 35: Couldn't find end of Start Tag custom line 1",
        ),
        (
            "<ruleset xmlns:规则=\"urn:m\"><规则:名称 属性=\"unterminated",
            "- On line 1, column 50: AttValue: ' expected\n- On line 1, column 50: attributes construct error\n- On line 1, column 50: Couldn't find end of Start Tag 名称 line 1",
        ),
    ] {
        let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(
            error.phpcs_message(b"\n").unwrap(),
            format!("ERROR: Ruleset rules.xml is not valid\n{detail}").as_bytes()
        );
    }
}

/// Namespace alias warnings retain their position inside a fatal attribute cascade.
#[test]
fn expanded_attribute_warnings_precede_unfinished_tag_detail() {
    let source =
        br#"<ruleset xmlns:m="urn:m" xmlns:n="urn:m"><m:custom m:a="1" n:a="2" b=no/></ruleset>"#;
    let error = ruleset::parse(Path::new("rules.xml"), source).unwrap_err();
    assert_eq!(error.phpcs_message(b"\n").unwrap(), b"ERROR: Ruleset rules.xml is not valid\n- On line 1, column 70: AttValue: \" or ' expected\n- On line 1, column 70: attributes construct error\n- On line 1, column 70: Namespaced Attribute a in 'urn:m' redefined\n- On line 1, column 70: Couldn't find end of Start Tag custom line 1");
}

/// Malformed duplicate input cannot retain more than the attribute recovery budget.
#[test]
fn namespace_recovery_bounds_completed_attribute_records() {
    let source = format!(
        "<ruleset xmlns:m='urn:m'><m:custom {}b=no/></ruleset>",
        "a='x' ".repeat(100_001)
    );
    let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Malformed);
    assert!(error.phpcs_message(b"\n").is_none());
}

/// Relative default namespace warnings precede later fatal syntax diagnostics.
#[test]
fn relative_default_namespace_warnings_keep_source_order_and_positions() {
    for (source, detail) in [
        (
            "<ruleset xmlns=\"relative\"><rule></arg></ruleset>",
            "- On line 1, column 26: xmlns: URI relative is not absolute\n- On line 1, column 39: Opening and ending tag mismatch: rule line 1 and arg",
        ),
        (
            "<ruleset xmlns=\"relative\" name=no>",
            "- On line 1, column 26: xmlns: URI relative is not absolute\n- On line 1, column 32: AttValue: \" or ' expected\n- On line 1, column 32: attributes construct error\n- On line 1, column 32: Couldn't find end of Start Tag ruleset line 1",
        ),
        (
            "<ruleset xmlns:m=\"relative\"><m:rule></m:arg></ruleset>",
            "- On line 1, column 45: Opening and ending tag mismatch: rule line 1 and arg",
        ),
    ] {
        let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(
            error.phpcs_message(b"\n").unwrap(),
            format!("ERROR: Ruleset rules.xml is not valid\n{detail}").as_bytes(),
            "{source}"
        );
    }
}

/// Warning-bearing or unverified namespace contexts cannot yield partial exact messages.
#[test]
fn namespace_diagnostic_recovery_refuses_unverified_warning_sequences() {
    for source in [
        "<ruleset xmlns=\"bad%ZZ\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><rule m:a=\"1\" n:a=\"2\" q:a=\"3\"></arg></ruleset>",
        "<ruleset xmlns:m=\"urn:m\" xmlns:m=\"urn:n\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"urn:m\"><m:custom xmlns:q=no a=\"x\"/></ruleset>",
        "<ruleset xmlns:m=\"urn:m\"><m:custom q:a=\"x\" b=no/></ruleset>",
        "<ruleset xmlns:m=\"urn:m\" xmlns:n=\"urn:m\"><m:custom m:a=\"x\" n:a=\"y\" q:a=\"z\" b=no/></ruleset>",
        "<ruleset xmlns:m=\"urn:m\"><m:custom xmlns:q=\"unterminated",
        "<ruleset xmlns:m=\"urn:m\"><q:custom",
        "<ruleset xmlns=\"//\"",
        "<ruleset xmlns:m=\"urn:m\"><m:custom><q:unknown></m:custom></ruleset>",
        "<ruleset xmlns:m=\"https://[broken\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"https://example.invalid/a%ZZ\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"https://example.invalid/path#part#other\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"https://example.invalid:bad/schema\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"https://example.invalid/has space\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"https://example.invalid/schema[part]\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"file:///schema\"><rule></arg></ruleset>",
        "<ruleset xmlns:m=\"https://[v1.unverified]/schema\"><rule></arg></ruleset>",
    ] {
        let failure = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert!(failure.phpcs_message(b"\n").is_none(), "{source}");
    }
}

#[test]
fn tag_recovery_refuses_unverified_syntax_and_excessive_error_lists() {
    for source in [
        "<?xml version='1.1'?><ruleset><rule></ruleset>",
        "<ruleset name='&#12Z;'><rule></ruleset>",
        "<ruleset name='&#x;'><rule></ruleset>",
        "<ruleset><rule></r:rule>",
        "<ruleset><description>&é;</description><rule></ruleset>",
        "<ruleset><:",
    ] {
        assert!(
            ruleset::parse(Path::new("rules.xml"), source.as_bytes())
                .unwrap_err()
                .phpcs_message(b"\n")
                .is_none()
        );
    }
    let source = format!(
        "<ruleset>{}{}",
        "<rule>".repeat(101),
        "</ruleset>".repeat(102)
    );
    let failure = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
    assert_eq!(failure.kind, ErrorKind::Malformed);
    assert!(failure.phpcs_message(b"\n").is_none());
}

#[test]
fn utf8_bom_preserves_valid_tag_offsets_and_mismatch_positions() {
    let source = b"\xef\xbb\xbf<ruleset name='BOM'><rule/></ruleset>";
    let document = ruleset::parse(Path::new("rules.xml"), source).unwrap();
    assert_eq!(document.source, source);
    assert!(
        matches!(&document.root.origin, Origin::Ruleset {bytes, ..} if bytes == &(3..source.len()))
    );
    let name = document.root.setting(SettingName::Name).unwrap();
    assert_eq!(document.lexical(name), Some(b"BOM".as_slice()));
    let failure = ruleset::parse(
        Path::new("rules.xml"),
        b"\xef\xbb\xbf<ruleset><rule></ruleset>",
    )
    .unwrap_err();
    assert_eq!(failure.phpcs_message(b"\n").unwrap(), b"ERROR: Ruleset rules.xml is not valid\n- On line 1, column 26: Opening and ending tag mismatch: rule line 1 and ruleset");
}

#[test]
fn lexical_xml_diagnostics_preserve_attribute_and_entity_cascades() {
    for (source, expected) in [
        (
            "<ruleset name=bad/>",
            "- On line 1, column 15: AttValue: \" or ' expected\n- On line 1, column 15: attributes construct error\n- On line 1, column 15: Couldn't find end of Start Tag ruleset line 1",
        ),
        (
            "<ruleset name=\"one\" name=\"two\"/>",
            "- On line 1, column 31: Attribute name redefined",
        ),
        (
            "<ruleset name=\"&missing;\"/>",
            "- On line 1, column 25: Entity 'missing' not defined",
        ),
        ("<ruleset></ruleset", "- On line 1, column 19: expected '>'"),
        (
            "<ruleset><!--open",
            "- On line 1, column 18: Comment not terminated",
        ),
    ] {
        let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(
            error.phpcs_message(b"\n").unwrap(),
            format!("ERROR: Ruleset rules.xml is not valid\n{expected}").as_bytes()
        );
    }
}

/// Recovery bounds must preserve a native failure rather than a partial error list.
#[test]
fn lexical_recovery_is_bounded_and_handles_arbitrary_byte_payloads() {
    let source = format!(
        "<ruleset name='&missing;'>{}</ruleset>",
        "&missing;".repeat(101)
    );
    let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Malformed);
    assert!(error.phpcs_message(b"\n").is_none());
    for byte in 0..=255 {
        for (prefix, suffix) in [
            (
                b"<ruleset name='".as_slice(),
                b"'><rule></ruleset>".as_slice(),
            ),
            (
                b"<ruleset><description>".as_slice(),
                b"</description><rule></ruleset>".as_slice(),
            ),
        ] {
            let source = [prefix, &[byte; 3], suffix].concat();
            let _ = ruleset::parse(Path::new("rules.xml"), &source);
        }
    }
}

#[test]
fn declaration_errors_and_cdata_previews_keep_pinned_detail() {
    for (source, detail) in [
        (
            "<?xml?><ruleset/>",
            "- On line 1, column 6: XML declaration allowed only at the start of the document",
        ),
        (
            "<?xml encoding=\"UTF-8\" version=\"1.0\"?><ruleset/>",
            "- On line 1, column 7: Malformed declaration expecting version\n- On line 1, column 7: Blank needed here\n- On line 1, column 24: parsing XML declaration: '?>' expected",
        ),
        (
            "<ruleset><![CDATA[open",
            "- On line 1, column 23: CData section not finished\nop",
        ),
        (
            "<ruleset><![CDATA[éx",
            "- On line 1, column 21: CData section not finished",
        ),
        (
            "<ruleset><description>]]>x]]></description><rule></ruleset>",
            "- On line 1, column 23: Sequence ']]>' not allowed in content\n- On line 1, column 26: Sequence ']]>' not allowed in content\n- On line 1, column 58: Opening and ending tag mismatch: rule line 1 and ruleset",
        ),
        (
            "<ruleset><description>]]>\n</description><rule></ruleset>",
            "- On line 1, column 23: Sequence ']]>' not allowed in content\n- On line 2, column 31: Opening and ending tag mismatch: rule line 2 and ruleset",
        ),
    ] {
        let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Malformed);
        assert_eq!(
            error.phpcs_message(b"\r\n").unwrap(),
            format!("ERROR: Ruleset rules.xml is not valid\r\n{detail}").as_bytes()
        );
    }
}

#[test]
fn namespace_metadata_preserves_qualified_names_values_and_scope_without_setting_flags() {
    let source = br#"<ruleset xmlns:p="urn:outer" name="visible" p:name="hidden"><rule xmlns:p="urn:inner" ref="A" p:phpcs-only="true"/><rule ref="B" p:ref="ignored"/></ruleset>"#;
    let document = ruleset::parse(Path::new("rules.xml"), source).unwrap();
    assert_eq!(
        document.root.setting(SettingName::Name).unwrap().decoded,
        b"visible"
    );
    let metadata = &document.root.namespace_attributes;
    assert_eq!(metadata[0].name, b"xmlns:p");
    assert_eq!(metadata[0].value.decoded, b"urn:outer");
    assert_eq!(metadata[1].name, b"p:name");
    assert_eq!(
        document.lexical(&metadata[1].value),
        Some(b"hidden".as_slice())
    );
    let first = &document.root.children[0];
    assert_eq!(first.namespace_attributes[0].value.decoded, b"urn:inner");
    assert!(first.setting(SettingName::CheckOnly).is_none());
    assert!(first.applies_to(Mode::Check) && first.applies_to(Mode::Fix));
    assert_eq!(
        document.root.children[1]
            .setting(SettingName::Reference)
            .unwrap()
            .decoded,
        b"B"
    );
    assert_eq!(document.source, source);
    let escaped = ruleset::parse(
        Path::new("rules.xml"),
        br#"<ruleset xmlns:p="urn:meta&amp;data" p:name="opaque"/>"#,
    )
    .unwrap();
    let uri = &escaped.root.namespace_attributes[0].value;
    assert_eq!(uri.decoded, b"urn:meta&data");
    assert_eq!(escaped.lexical(uri), Some(b"urn:meta&amp;data".as_slice()));
}

/// The xsi spelling retains compatibility views without imposing a schema URI.
#[test]
fn xsi_namespace_uri_is_opaque_metadata_with_lossless_compatibility_views() {
    for uri in ["urn:metadata", "urn:meta&amp;data", "not a URI"] {
        let source = format!(
            "<ruleset xsi:noNamespaceSchemaLocation=\"never-fetch.xsd\" xmlns:xsi=\"{uri}\" name=\"visible\"><rule xsi:ref=\"hidden\" ref=\"A\"/></ruleset>"
        );
        let document = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap();
        let root = &document.root;
        assert_eq!(root.setting(SettingName::Name).unwrap().decoded, b"visible");
        let metadata = &root.namespace_attributes;
        assert_eq!(metadata[0].name, b"xsi:noNamespaceSchemaLocation");
        assert_eq!(metadata[1].name, b"xmlns:xsi");
        for (name, index) in [
            (SettingName::SchemaLocation, 0),
            (SettingName::SchemaNamespace, 1),
        ] {
            assert_eq!(root.setting(name).unwrap(), &metadata[index].value);
        }
        assert_eq!(document.lexical(&metadata[1].value), Some(uri.as_bytes()));
        assert_eq!(
            metadata[1].value.decoded,
            uri.replace("&amp;", "&").as_bytes()
        );
        assert_eq!(
            root.children[0]
                .setting(SettingName::Reference)
                .unwrap()
                .decoded,
            b"A"
        );
        assert_eq!(document.source, source.as_bytes());
    }
    for source in [
        br#"<ruleset xsi:noNamespaceSchemaLocation="unbound.xsd"/>"#.as_slice(),
        br#"<ruleset xmlns:xsi=""/>"#,
        br#"<ruleset xmlns:xsi="http://www.w3.org/XML/1998/namespace"/>"#,
    ] {
        assert!(ruleset::parse(Path::new("rules.xml"), source).is_err());
    }
}

#[test]
fn namespace_attributes_may_precede_declarations_and_empty_child_bindings_do_not_leak() {
    let document = ruleset::parse(Path::new("rules.xml"),br#"<ruleset s:noNamespaceSchemaLocation="never-fetch.xsd" xmlns:s="http://www.w3.org/2001/XMLSchema-instance"><rule xmlns:p="urn:p" p:ref="ignored"/></ruleset>"#).unwrap();
    assert_eq!(
        document.root.namespace_attributes[0].name,
        b"s:noNamespaceSchemaLocation"
    );
    assert_eq!(document.root.namespace_attributes[1].name, b"xmlns:s");
    let default = ruleset::parse(
        Path::new("rules.xml"),
        br#"<ruleset xmlns="urn:default"><rule xmlns=""/></ruleset>"#,
    )
    .unwrap();
    assert_eq!(default.root.namespace_attributes[0].name, b"xmlns");
    assert_eq!(
        default.root.children[0].namespace_attributes[0]
            .value
            .decoded,
        b""
    );
    for source in [
        br#"<ruleset><rule xmlns:p="urn:p"/><rule p:ref="unbound"/></ruleset>"#.as_slice(),
        br#"<ruleset><rule xmlns:p="urn:p"><properties p:name="metadata"/></rule><rule p:ref="unbound"/></ruleset>"#,
        br#"<ruleset><rule xmlns:p="urn:p"/><p:rule/></ruleset>"#,
        br#"<ruleset xmlns:xml="urn:wrong"/>"#,
        br#"<ruleset xmlns:xmlns="urn:wrong"/>"#,
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );
    }
}

/// Metadata work is bounded cumulatively, including closed sibling scopes.
#[test]
fn namespace_metadata_count_has_an_explicit_resource_limit() {
    for element in ["<rule p:a='' p:b=''/>\n", "<p:custom a='' b=''/>\n"] {
        let source = format!(
            "<ruleset xmlns:p='urn:p'>{}</ruleset>",
            element.repeat(50_000)
        );
        let error = ruleset::parse(Path::new("rules.xml"), source.as_bytes()).unwrap_err();
        assert_eq!(error.kind, ErrorKind::ResourceLimit);
        assert!(error.message.contains("namespace attribute limit"));
    }
}

/// Inert metadata still requires well-formed names, attributes and bound prefixes.
#[test]
fn qualified_metadata_validates_nested_xml_and_restores_prefix_scope() {
    for source in [
        br#"<ruleset xmlns:m="urn:m"><m:custom><1bad/></m:custom></ruleset>"#.as_slice(),
        br#"<ruleset xmlns:m="urn:m"><m:custom 1bad="x"/></ruleset>"#,
        br#"<ruleset xmlns:m="urn:m"><m:custom a="1" a="2"/></ruleset>"#,
        br#"<ruleset xmlns:m="urn:m"><m:custom>&missing;</m:custom></ruleset>"#,
        br#"<ruleset xmlns:m="urn:m"><m:custom><unknown></m:custom></ruleset>"#,
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .kind,
            ErrorKind::Malformed
        );
    }
    for source in [
        br#"<ruleset><m:custom xmlns:m="urn:m"/><m:custom/></ruleset>"#.as_slice(),
        br#"<ruleset xmlns:m="urn:m"><m:custom><q:unknown/></m:custom></ruleset>"#,
        br#"<ruleset xmlns:m="urn:m"><m:custom><unknown q:a="x"/></m:custom></ruleset>"#,
        br#"<ruleset xmlns:m="urn:m"><m:custom xmlns:q="urn:q"/><rule q:ref="x"/></ruleset>"#,
    ] {
        assert_eq!(
            ruleset::parse(Path::new("rules.xml"), source)
                .unwrap_err()
                .kind,
            ErrorKind::Unsupported
        );
    }
}
