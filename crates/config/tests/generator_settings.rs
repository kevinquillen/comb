use comb_config::{
    persistent::Data,
    ruleset::{
        Mode,
        settings::{Error, Generator, Settings},
    },
};

#[test]
fn canonical_generators_protect_the_first_successful_assignment() {
    let d = tempfile::tempdir().unwrap();
    for (raw, expected) in [
        ("tEXt", Generator::Text),
        ("html", Generator::Html),
        ("MARKDOWN", Generator::Markdown),
    ] {
        let state = Settings::default()
            .apply(
                &[
                    format!("--generator={raw}").into_bytes(),
                    b"--generator=Bad".to_vec(),
                ],
                d.path(),
            )
            .unwrap();
        assert_eq!(state.generator, Some(expected));
    }
    let mut data = Data::default();
    data.set(b"generator", Some(b"HTML")).unwrap();
    assert_eq!(Settings::restore(&data).generator, None);
}

#[test]
fn invalid_names_are_raw_transactional_and_bounded() {
    let d = tempfile::tempdir().unwrap();
    let initial = Settings::default();
    for value in [b"".as_slice(), b" Text ", b"Text,HTML", b"Bad\nName\0\xff"] {
        let mut arg = b"--generator=".to_vec();
        arg.extend_from_slice(value);
        assert!(
            matches!(initial.apply(&[b"--colors".to_vec(),arg],d.path()),Err(Error::InvalidGenerator(raw)) if raw==value)
        );
        assert_eq!(initial.generator, None);
        assert!(!initial.colors);
    }
    assert!(matches!(
        initial.apply(&[vec![b'x'; 8 * 1024 * 1024 + 1]], d.path()),
        Err(Error::Limit)
    ));
}

#[test]
fn fixing_and_bare_syntax_return_the_original_unknown_option() {
    let d = tempfile::tempdir().unwrap();
    for arg in [
        b"--generator=Text".to_vec(),
        b"--generator=Bad\xff".to_vec(),
        b"--generator".to_vec(),
    ] {
        assert!(
            matches!(Settings::default().with_mode(Mode::Fix).apply(std::slice::from_ref(&arg),d.path()),Err(Error::Unknown(raw)) if raw==arg)
        );
    }
    assert!(
        matches!(Settings::default().apply(&[b"--generator".to_vec()],d.path()),Err(Error::Unknown(raw)) if raw==b"--generator")
    );
}
