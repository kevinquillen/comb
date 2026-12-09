use comb_config::persistent::{Data, Error};

#[test]
fn literals_roundtrip_raw_bytes_and_keep_update_delete_order() {
    let mut data = Data::parse(b"<?php\n$phpCodeSnifferConfig = ['first'=>'one','0'=>'zero', '01'=>'leading', 'first'=>'last'];\n?>\n").unwrap();
    assert_eq!(data.get(b"first"), Some(b"last".as_slice()));
    data.set(b"first", Some(b"'\\\0\xff\r\n")).unwrap();
    data.set(b"0", None).unwrap();
    data.set(b"0", Some(b"new")).unwrap();
    assert_eq!(
        data.entries()
            .iter()
            .map(|(k, _)| k.as_slice())
            .collect::<Vec<_>>(),
        [b"first".as_slice(), b"01", b"0"]
    );
    let encoded = data.encode().unwrap();
    assert_eq!(Data::parse(&encoded).unwrap(), data);
    assert!(encoded.windows(4).any(|bytes| bytes == b"\"\\0\""));
}

#[test]
fn executable_or_ambiguous_php_fails_closed_with_offsets() {
    for source in [
        b"<?php system('echo bad');".as_slice(),
        b"<?php $phpCodeSnifferConfig = ['x'=>getenv('HOME')];",
        b"<?php $phpCodeSnifferConfig = ['x'=>\"$secret\"];",
        b"<?php $phpCodeSnifferConfig = ['x'=>null];",
        b"<?php $phpCodeSnifferConfig = ['x'=>'a']; echo 'bad';",
        b"<?php $phpCodeSnifferConfig = ['x'=>'unterminated];",
        b"<?php $other = [];",
        b"<?php$phpCodeSnifferConfig=[];",
    ] {
        assert!(
            matches!(Data::parse(source), Err(Error::Syntax { offset }) if offset <= source.len())
        );
    }
    assert!(matches!(
        Data::parse(&vec![b' '; 8 * 1024 * 1024 + 1]),
        Err(Error::Limit)
    ));
}

#[test]
fn limits_leave_data_unchanged_and_truncated_documents_fail() {
    let mut data = Data::default();
    data.set(b"key", Some(b"value")).unwrap();
    let before = data.clone();
    assert_eq!(
        data.set(b"large", Some(&vec![b'x'; 8 * 1024 * 1024])),
        Err(Error::Limit)
    );
    assert_eq!(data, before);
    data.set(b"key", Some(&vec![b'\''; 4 * 1024 * 1024]))
        .unwrap();
    assert_eq!(data.encode(), Err(Error::Limit));
    let source = b"<?php $phpCodeSnifferConfig = array ('x' => 'value',);";
    for end in 0..source.len() {
        assert!(matches!(
            Data::parse(&source[..end]),
            Err(Error::Syntax { .. })
        ));
    }
    assert_eq!(
        Data::parse(source).unwrap().get(b"x"),
        Some(b"value".as_slice())
    );
}

#[test]
fn runtime_protection_is_first_wins_and_failed_values_do_not_protect_a_key() {
    use comb_config::persistent::Runtime;
    let mut runtime = Runtime::new(Data::default());
    assert!(runtime.set_runtime(b"key", b"first").unwrap());
    assert!(!runtime.set_runtime(b"key", b"second").unwrap());
    assert!(!runtime.set(b"key", None).unwrap());
    assert_eq!(runtime.data().get(b"key"), Some(b"first".as_slice()));
    assert_eq!(
        runtime.set_runtime(b"large", &vec![b'x'; 8 * 1024 * 1024]),
        Err(Error::Limit)
    );
    assert!(runtime.set(b"large", Some(b"small")).unwrap());
    assert_eq!(runtime.data().get(b"large"), Some(b"small".as_slice()));
}

#[test]
fn restored_defaults_are_not_first_value_protected() {
    use comb_config::ruleset::settings::Settings;
    let mut data = Data::default();
    for (key, value) in [
        (b"severity".as_slice(), b"7".as_slice()),
        (b"warning_severity", b"9"),
        (b"show_warnings", b"0"),
        (b"colors", b"00"),
    ] {
        data.set(key, Some(value)).unwrap();
    }
    let state = Settings::restore(&data);
    assert_eq!(state.error_severity, 7);
    assert_eq!(state.warning_severity, 0);
    assert!(state.colors);
    let d = tempfile::tempdir().unwrap();
    let changed = state
        .apply(
            &[b"--warning-severity=4".to_vec(), b"--no-colors".to_vec()],
            d.path(),
        )
        .unwrap();
    assert_eq!(changed.warning_severity, 4);
    assert!(!changed.colors);
}
