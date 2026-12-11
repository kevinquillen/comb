use comb_config::{
    persistent::Data,
    ruleset::{
        Mode,
        settings::{Error, Settings},
    },
};

#[test]
fn action_flags_are_independent_of_quiet_and_repeat_unconditionally() {
    let d = tempfile::tempdir().unwrap();
    for mode in [Mode::Check, Mode::Fix] {
        let initial = Settings::default().with_mode(mode);
        let mut state = initial.apply(&[b"-qave".to_vec()], d.path()).unwrap();
        assert!(state.interactive && state.explain && state.quiet);
        assert_eq!(state.verbosity, 0);
        assert!(!initial.interactive && !initial.explain);
        state.interactive = false;
        state.explain = false;
        let again = state.apply(&[b"-ae".to_vec()], d.path()).unwrap();
        assert!(again.interactive && again.explain);
    }
}

#[test]
fn stored_values_do_not_enable_actions_and_failed_clusters_rollback() {
    let d = tempfile::tempdir().unwrap();
    let mut data = Data::default();
    data.set(b"interactive", Some(b"1")).unwrap();
    data.set(b"explain", Some(b"1")).unwrap();
    let initial = Settings::restore(&data);
    assert!(!initial.interactive && !initial.explain);
    assert!(
        matches!(initial.apply(&[b"-aez".to_vec()],d.path()),Err(Error::Unknown(raw)) if raw==b"-z")
    );
    assert!(!initial.interactive && !initial.explain);
}
