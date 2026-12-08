use comb_config::discovery::{OptionError, Source, select_standard_options};
use std::{ffi::OsString, path::Path};

#[test]
fn last_nonempty_value_wins_and_empty_options_suppress_discovery() {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("phpcs.xml"), b"not parsed").unwrap();
    let result = select_standard_options(
        d.path(),
        &["psr12".into()],
        &[b"--standard=psr1".to_vec(), b"--standard=".to_vec()],
        &["PSR1".into(), "PSR12".into()],
    )
    .unwrap();
    assert_eq!(result.source, Source::CommandLine);
    assert_eq!(result.standards, [OsString::from("PSR1")]);
    assert_eq!(
        select_standard_options(d.path(), &[], &[], &[])
            .unwrap()
            .source,
        Source::Project
    );
}

#[test]
fn catalog_order_and_ascii_case_preserve_unknown_names_and_duplicates() {
    let result = select_standard_options(
        Path::new("unused"),
        &[],
        &["--standard=case,CASE,PHÄR,phär,./case".as_bytes().to_vec()],
        &["Case".into(), "case".into(), "Phär".into()],
    )
    .unwrap();
    assert_eq!(
        result.standards,
        ["Case", "Case", "PHÄR", "Phär", "./case"].map(OsString::from)
    );
}

#[test]
fn malformed_tokens_and_resource_limits_are_explicit_errors() {
    for token in [
        b"--help".as_slice(),
        b"--standard",
        b"file.php",
        b"--Standard=PSR12",
    ] {
        assert!(
            matches!(select_standard_options(Path::new("unused"), &[], &[token.to_vec()], &[]), Err(OptionError::UnexpectedArgument(bytes)) if bytes == token)
        );
    }
    for token in [
        vec![b'x'; 8 * 1024 * 1024 + 1],
        [b"--standard=".as_slice(), &vec![b','; 100_000]].concat(),
    ] {
        assert!(matches!(
            select_standard_options(Path::new("unused"), &[], &[token], &[]),
            Err(OptionError::Limit)
        ));
    }
    assert!(matches!(
        select_standard_options(Path::new("unused"), &vec!["a".into(); 100_001], &[], &[]),
        Err(OptionError::Limit)
    ));
}

#[test]
fn maximum_split_list_is_accepted_and_discovery_errors_remain_typed() {
    let options = [[b"--standard=".as_slice(), &vec![b','; 99_999]].concat()];
    let result = select_standard_options(Path::new("unused"), &[], &options, &[]).unwrap();
    assert_eq!(result.standards, vec![OsString::new(); 100_000]);
    let d = tempfile::tempdir().unwrap();
    assert!(
        matches!(select_standard_options(&d.path().join("absent"), &[], &[], &[]), Err(OptionError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound)
    );
}

#[cfg(unix)]
#[test]
fn unix_bytes_are_preserved_without_creating_invalid_filenames() {
    use std::os::unix::ffi::OsStringExt;
    let raw = OsString::from_vec(vec![0xff, b'A']);
    let result = select_standard_options(
        Path::new("unused"),
        &[],
        &[b"--standard=\xffa,,\0x".to_vec()],
        std::slice::from_ref(&raw),
    )
    .unwrap();
    assert_eq!(
        result.standards,
        [raw, OsString::new(), OsString::from_vec(b"\0x".to_vec())]
    );
}

#[cfg(not(unix))]
#[test]
fn non_utf8_options_fail_without_lossy_conversion() {
    assert!(
        matches!(select_standard_options(Path::new("unused"), &[], &[b"--standard=\xff".to_vec()], &[]), Err(OptionError::Encoding(bytes)) if bytes == [0xff])
    );
}
