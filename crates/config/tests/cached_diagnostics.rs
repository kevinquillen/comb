use comb_config::{
    persistent::Data,
    ruleset::{ConfigurationDiagnostic as Diagnostic, Mode, includes, parse, rules},
    startup,
};
use std::fs;

/// Startup retains all cached classes in operation order before a zero-sniff result.
#[test]
fn mixed_cache_retains_typed_order_and_startup_finalization() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("ruleset.xml");
    fs::write(&root, b"<ruleset><rule ref='Missing.One.Sniff'><properties><property name='a' type='array' value='one,two'/><property name='b' type='array' value='three,four'/></properties><type>INVALID</type></rule></ruleset>").unwrap();
    let initial = startup::initialize(
        &[format!("--standard={}", root.display()).into_bytes()],
        temp.path(),
        temp.path(),
        &Data::default(),
    )
    .unwrap();
    let error = startup::load(&initial, Mode::Check, temp.path(), temp.path()).unwrap_err();
    match error {
        startup::LoadError::Plan(includes::Error::CachedDiagnostics {
            diagnostics,
            selected_sniffs,
            startup_finalized,
        }) => {
            assert!(!selected_sniffs);
            assert!(startup_finalized);
            assert_eq!(
                diagnostics,
                vec![
                    Diagnostic::MissingReference("Missing.One.Sniff".into()),
                    Diagnostic::InvalidMessageType {
                        message_type: b"invalid".to_vec(),
                        code: b"Missing.One.Sniff".to_vec()
                    },
                    Diagnostic::LegacyArray {
                        property: b"a".to_vec(),
                        code: b"Missing.One.Sniff".to_vec()
                    },
                    Diagnostic::LegacyArray {
                        property: b"b".to_vec(),
                        code: b"Missing.One.Sniff".to_vec()
                    },
                ]
            );
        }
        other => panic!("unexpected failure: {other}"),
    }
    assert!(initial.settings.files.is_empty());
}

/// Public rule applications still return the first failure and leave prior state intact.
#[test]
fn public_rule_application_keeps_first_error_before_later_unsupported_settings() {
    let original = parse(
        std::path::Path::new("original.xml"),
        b"<ruleset><rule ref='Internal.NoCodeFound'><severity>4</severity></rule></ruleset>",
    )
    .unwrap();
    let invalid = parse(std::path::Path::new("invalid.xml"), b"<ruleset><rule ref='Internal.NoCodeFound'><severity>9</severity><type>bad</type><properties><property name='unsupported[]' value='x'/></properties></rule></ruleset>").unwrap();
    let mut table = rules::Table::default();
    table
        .apply(&original.root.children[0], &[], Mode::Check)
        .unwrap();
    let error = table
        .apply(&invalid.root.children[0], &[], Mode::Check)
        .unwrap_err();
    assert!(matches!(error, rules::Error::InvalidMessageType { .. }));
    assert_eq!(table.targets.len(), 1);
    assert_eq!(table.targets[0].severity.as_ref().unwrap().value, 4);
    assert!(table.targets[0].properties.is_empty());
}

/// Deferred file-input failures take precedence over every cached pre-registration class.
#[test]
fn missing_file_default_supersedes_the_mixed_cache() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("ruleset.xml");
    fs::write(&root, b"<ruleset><rule ref='Missing.One.Sniff'><type>bad</type></rule><file>missing.php</file></ruleset>").unwrap();
    let initial = startup::initialize(
        &[format!("--standard={}", root.display()).into_bytes()],
        temp.path(),
        temp.path(),
        &Data::default(),
    )
    .unwrap();
    assert!(matches!(
        startup::load(&initial, Mode::Check, temp.path(), temp.path()),
        Err(startup::LoadError::Settings(_))
    ));
    assert!(initial.settings.files.is_empty());
}

/// Only finalized zero-selection startup errors may render the registration count.
#[test]
fn mixed_cache_formatter_rejects_planning_and_registration_dependent_contexts() {
    for (selected_sniffs, startup_finalized) in [(false, false), (true, false), (true, true)] {
        let error = includes::Error::CachedDiagnostics {
            diagnostics: vec![Diagnostic::ReservedInternal],
            selected_sniffs,
            startup_finalized,
        };
        assert!(error.phpcs_message(b"\n").is_none());
    }
}

/// Multiline messages receive one error prefix and preserve raw value bytes/CRLF.
#[test]
fn cached_multiline_messages_preserve_raw_bytes_and_platform_separators() {
    let error = includes::Error::CachedDiagnostics {
        diagnostics: vec![Diagnostic::LegacyArray {
            property: b"name-\xff".to_vec(),
            code: b"Internal.\xfe.Code".to_vec(),
        }],
        selected_sniffs: false,
        startup_finalized: true,
    };
    assert_eq!(error.phpcs_message(b"\r\n").unwrap(), b"ERROR: Passing an array of values to a property using a comma-separated string\r\nis no longer supported since PHP_CodeSniffer 4.0.0.\r\nThe unsupported syntax was used for property \"name-\xff\"\r\nfor sniff \"Internal.\xfe.Code\".\r\nPass array values via <element [key=\"...\" ]value=\"...\"> nodes instead.\r\nERROR: No sniffs were registered.");
}
