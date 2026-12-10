use comb_config::{
    discovery::Source,
    persistent::Data,
    ruleset::settings,
    startup::{self, Error},
};
use std::fs;

#[test]
fn constructor_discovery_preserves_one_project_path_and_empty_explicit_defaults() {
    let d = tempfile::tempdir().unwrap();
    let cwd = d.path().join("project, space café");
    fs::create_dir_all(&cwd).unwrap();
    fs::write(cwd.join("phpcs.xml.dist"), b"not parsed").unwrap();
    let mut data = Data::default();
    data.set(b"default_standard", Some(b"PSR1")).unwrap();
    let selected = startup::initialize(&[], &cwd, d.path(), &data).unwrap();
    assert_eq!(selected.source, Source::Project);
    assert_eq!(
        selected.settings.standards,
        [cwd.canonicalize()
            .unwrap()
            .join("phpcs.xml.dist")
            .as_os_str()
            .as_encoded_bytes()
            .to_vec()]
    );
    let explicit = startup::initialize(&[b"--standard=".to_vec()], &cwd, d.path(), &data).unwrap();
    assert_eq!(explicit.source, Source::CommandLine);
    assert_eq!(explicit.settings.standards, [b"PSR1".to_vec()]);
    assert_eq!(explicit.runtime.data(), &data);
}

#[test]
fn runtime_catalog_changes_do_not_restore_prior_defaults_or_selections() {
    let d = tempfile::tempdir().unwrap();
    for path in ["first/Style", "second/STYLE"] {
        fs::create_dir_all(d.path().join(path)).unwrap();
        fs::write(d.path().join(path).join("ruleset.xml"), b"INERT").unwrap();
    }
    let mut data = Data::default();
    data.set(b"severity", Some(b"2")).unwrap();
    data.set(b"installed_paths", Some(b"first")).unwrap();
    let args = [
        b"--standard=style".to_vec(),
        b"--runtime-set".to_vec(),
        b"installed_paths".to_vec(),
        b"second".to_vec(),
        b"--runtime-set".to_vec(),
        b"severity".to_vec(),
        b"9".to_vec(),
    ];
    let early = startup::initialize(&args, d.path(), d.path(), &data).unwrap();
    assert_eq!(early.settings.standards, [b"Style".to_vec()]);
    assert_eq!(early.settings.error_severity, 2);
    assert_eq!(early.runtime.data().get(b"severity"), Some(b"9".as_slice()));
    let mut later = args.to_vec();
    later.extend([
        b"--runtime-set".to_vec(),
        b"installed_paths".to_vec(),
        b"first".to_vec(),
        b"--standard=style".to_vec(),
    ]);
    let mut late = startup::initialize(&later, d.path(), d.path(), &data).unwrap();
    assert_eq!(late.settings.standards, [b"STYLE".to_vec()]);
    assert!(!late.runtime.set(b"installed_paths", None).unwrap());
    assert_eq!(data.get(b"installed_paths"), Some(b"first".as_slice()));
}

#[test]
fn constructor_failures_preserve_order_limits_and_input_data() {
    let d = tempfile::tempdir().unwrap();
    let data = Data::default();
    assert!(matches!(
        startup::initialize(
            &[b"--runtime-set".to_vec(), b"severity".to_vec()],
            d.path(),
            d.path(),
            &data
        ),
        Err(Error::RuntimeArguments)
    ));
    let args = [
        b"--bogus".to_vec(),
        b"--runtime-set".to_vec(),
        b"installed_paths".to_vec(),
        b"phar://unsupported".to_vec(),
        b"--standard=PSR1".to_vec(),
    ];
    assert!(
        matches!(startup::initialize(&args, d.path(), d.path(), &data), Err(Error::Settings(settings::Error::Unknown(v))) if v == b"--bogus")
    );
    let inert = [
        b"--standard=".to_vec(),
        b"--runtime-set".to_vec(),
        b"installed_paths".to_vec(),
        b"phar://unsupported".to_vec(),
    ];
    assert!(startup::initialize(&inert, d.path(), d.path(), &data).is_ok());
    assert!(matches!(
        startup::initialize(&vec![vec![]; 100_001], d.path(), d.path(), &data),
        Err(Error::Settings(settings::Error::Limit))
    ));
    assert_eq!(data, Data::default());
}
