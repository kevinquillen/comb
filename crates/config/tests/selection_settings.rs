use comb_config::{
    persistent::Data,
    ruleset::settings::{Error, Settings},
};

#[test]
fn selection_restoration_and_cli_precedence_preserve_bytes_and_sticky_timing() {
    let mut data = Data::default();
    data.set(b"default_standard", Some(b"psr2,Unknown,,psr12"))
        .unwrap();
    data.set(b"report_format", Some(b"PERFORMANCE")).unwrap();
    data.set(b"encoding", Some(b"ASCII\xff")).unwrap();
    let names = ["PSR2".into(), "PSR12".into()];
    let state = Settings::restore_selection(&data, &names).unwrap();
    assert_eq!(
        state.standards,
        [
            b"PSR2".to_vec(),
            b"Unknown".to_vec(),
            vec![],
            b"PSR12".to_vec()
        ]
    );
    assert_eq!(state.encoding, b"ascii\xff");
    assert!(state.track_time);
    let d = tempfile::tempdir().unwrap();
    let next = state
        .apply(
            &[
                b"--report=json".to_vec(),
                b"--report=full".to_vec(),
                b"--encoding=UTF-8".to_vec(),
                b"--encoding=ASCII".to_vec(),
            ],
            d.path(),
        )
        .unwrap();
    assert!(next.track_time);
    assert_eq!(next.encoding, b"utf-8");
    assert_eq!(next.reports.len(), 1);
}

#[test]
fn a_new_catalog_affects_future_assignments_and_limits_fail_transactionally() {
    let d = tempfile::tempdir().unwrap();
    let state = Settings::restore_selection(&Data::default(), &["PSR12".into(), "Case".into()])
        .unwrap()
        .apply(&[b"--standard=case".to_vec()], d.path())
        .unwrap();
    let state = state.with_standard_catalog(&["case".into()]).unwrap();
    assert_eq!(state.standards, [b"Case".to_vec()]);
    assert_eq!(
        state
            .apply(&[b"--standard=".to_vec()], d.path())
            .unwrap()
            .standards,
        state.standards
    );
    assert_eq!(
        state
            .apply(&[b"--standard=CASE".to_vec()], d.path())
            .unwrap()
            .standards,
        [b"case".to_vec()]
    );
    let mut token = b"--standard=".to_vec();
    token.extend(vec![b','; 100_000]);
    assert!(matches!(state.apply(&[token], d.path()), Err(Error::Limit)));
    assert_eq!(state.standards, [b"Case".to_vec()]);
    let mut data = Data::default();
    data.set(b"default_standard", Some(&vec![b','; 100_000]))
        .unwrap();
    assert!(matches!(
        Settings::restore_selection(&data, &[]),
        Err(Error::Limit)
    ));
}
