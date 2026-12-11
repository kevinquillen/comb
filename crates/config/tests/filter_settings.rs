use comb_config::{
    persistent::Data,
    ruleset::{
        Mode,
        settings::{Error, Settings},
    },
};

#[test]
fn filter_selectors_preserve_bytes_and_protect_the_first_value_in_both_modes() {
    let d = tempfile::tempdir().unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        for value in [
            b"".as_slice(),
            b"0",
            b" GitModified ",
            b"./missing/Filter.php",
            b"Raw\0\xff\n",
        ] {
            let mut token = b"--filter=".to_vec();
            token.extend_from_slice(value);
            let initial = Settings::default().with_mode(mode);
            let state = initial
                .apply(&[token, b"--filter=Later".to_vec()], d.path())
                .unwrap();
            assert_eq!(state.filter.as_deref(), Some(value));
            assert_eq!(initial.filter, None);
        }
    }
}

#[test]
fn stored_filter_is_ignored_and_unknown_syntax_rolls_back() {
    let d = tempfile::tempdir().unwrap();
    let mut data = Data::default();
    data.set(b"filter", Some(b"GitModified")).unwrap();
    let initial = Settings::restore(&data);
    assert_eq!(initial.filter, None);
    assert!(matches!(
        initial.apply(&[b"--filter=First".to_vec(), b"--bogus".to_vec()], d.path()),
        Err(Error::Unknown(_))
    ));
    assert_eq!(initial.filter, None);
    assert!(
        matches!(initial.apply(&[b"--filter".to_vec()],d.path()),Err(Error::Unknown(raw)) if raw==b"--filter")
    );
}
