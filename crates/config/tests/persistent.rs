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
