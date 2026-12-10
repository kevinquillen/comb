use comb_config::{
    persistent::Data,
    ruleset::{
        Mode,
        settings::{Error, Settings},
    },
    startup,
};
use std::fs;

#[test]
fn php_filter_trim_dedup_and_first_value_history_are_preserved() {
    let d = tempfile::tempdir().unwrap();
    let initial = Settings::default();
    let state = initial
        .apply(
            &[
                b"--sniffs= \0Std.Cat.One\x0b,std.cat.one,0,,..".to_vec(),
                b"--exclude=Other.Cat.Two".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert_eq!(state.sniffs, [b"Std.Cat.One".to_vec(), b"..".to_vec()]);
    assert_eq!(state.exclude, [b"Other.Cat.Two".to_vec()]);
    assert_eq!(
        state
            .apply(
                &[b"--sniffs=Bad".to_vec(), b"--exclude=".to_vec()],
                d.path()
            )
            .unwrap(),
        state
    );
    assert!(initial.sniffs.is_empty());
    assert!(matches!(
        initial.apply(&[b"--colors".to_vec(), b"--sniffs=0,,".to_vec()], d.path()),
        Err(Error::SniffCodes(_))
    ));
    assert!(!initial.colors);
    let many = format!("--sniffs={}A.B.C", "A.B.C,".repeat(100_000));
    assert!(matches!(
        initial.apply(&[many.into_bytes()], d.path()),
        Err(Error::Limit)
    ));
}

#[test]
fn errors_retain_order_suggestions_and_raw_bytes_in_rendered_diagnostics() {
    let d = tempfile::tempdir().unwrap();
    let failure = Settings::default().apply(&[b"--exclude=STD.Cat.One,Standard,Std.Cat, std.cat.one.Code ,Other.Cat.Two.Code.More".to_vec()], d.path()).unwrap_err();
    let Error::SniffCodes(details) = failure else {
        panic!("expected typed sniff-code error")
    };
    assert_eq!(
        details.problems,
        [
            b"Standard codes are not supported: Standard".to_vec(),
            b"Category codes are not supported: Std.Cat".to_vec(),
            b"Message codes are not supported: std.cat.one.Code".to_vec(),
            b"Too many parts: Other.Cat.Two.Code.More".to_vec()
        ]
    );
    assert_eq!(
        details.suggestion,
        [b"STD.Cat.One".to_vec(), b"Other.Cat.Two".to_vec()]
    );
    let Error::SniffCodes(raw) = Settings::default()
        .apply(&[b"--sniffs=Bad\nName\xff".to_vec()], d.path())
        .unwrap_err()
    else {
        panic!("expected raw diagnostic")
    };
    let rendered = raw.diagnostic(b"\r\n");
    assert!(
        rendered
            .windows(b"Bad\nName\xff".len())
            .any(|part| part == b"Bad\nName\xff")
    );
    assert!(rendered.windows(2).any(|part| part == b"\r\n"));
}

#[test]
fn registration_uses_initial_lists_final_cache_and_deduplicated_class_keys() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("Sniffs/Category")).unwrap();
    fs::write(d.path().join("Sniffs/Category/OneSniff.php"), b"INERT").unwrap();
    let root = d.path().join("phpcs.xml");
    fs::write(
        &root,
        b"<ruleset><arg name='sniffs' value='XML.Cat.One'/></ruleset>",
    )
    .unwrap();
    let args = [b"--sniffs=A.B\\C.D,A.B.C\\D".to_vec()];
    let initial = startup::initialize(&args, d.path(), d.path(), &Data::default()).unwrap();
    let loaded = startup::load(&initial, Mode::Check, d.path(), d.path()).unwrap();
    assert_eq!(
        loaded.registration.restrictions,
        [b"a\\sniffs\\b\\c\\dsniff".to_vec()]
    );
    assert_eq!(loaded.selected.plan.sniffs.len(), 1);
    let xml_only = startup::initialize(&[], d.path(), d.path(), &Data::default()).unwrap();
    let loaded = startup::load(&xml_only, Mode::Check, d.path(), d.path()).unwrap();
    assert_eq!(loaded.settings.sniffs, [b"XML.Cat.One".to_vec()]);
    assert!(loaded.registration.restrictions.is_empty());
    fs::write(&root, b"<ruleset><arg name='cache'/></ruleset>").unwrap();
    let loaded = startup::load(&initial, Mode::Check, d.path(), d.path()).unwrap();
    assert!(loaded.registration.restrictions.is_empty());
    assert_eq!(loaded.selected.plan.sniffs.len(), 1);
}
