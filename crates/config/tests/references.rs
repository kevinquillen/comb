use comb_config::ruleset::references::{self, Context, Selection};
use std::{
    fs,
    path::{Path, PathBuf},
};

/// Build an inert filesystem layout and query it without loading file contents.
fn query(base: &Path, reference: &str, history: &[PathBuf]) -> references::Lookup {
    references::locate(
        reference,
        &Context {
            cwd: base,
            ruleset_dir: base,
            roots: &[base.join("vendor")],
            history,
        },
    )
    .unwrap()
}

#[test]
fn sniff_and_message_ids_share_a_file_and_categories_expand_nested_files() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir_all(d.path().join("vendor/Fixture/Sniffs/Category/Nested")).unwrap();
    fs::write(d.path().join("vendor/Fixture/ruleset.xml"), b"<ruleset/>").unwrap();
    let file = d.path().join("vendor/Fixture/Sniffs/Category/OneSniff.php");
    fs::write(&file, b"inert bytes").unwrap();
    let one = query(d.path(), "Fixture.Category.One", &[]);
    assert_eq!(
        one.selection,
        Selection::Sniffs(vec![file.canonicalize().unwrap()])
    );
    assert_eq!(
        one,
        query(d.path(), "Fixture.Category.One.Message.More", &[])
    );
    assert_eq!(
        query(d.path(), "Fixture.Category", &[]).selection,
        one.selection
    );
}

#[test]
fn history_uses_the_last_existing_candidate_and_direct_files_return_history_changes() {
    let d = tempfile::tempdir().unwrap();
    let mut history = Vec::new();
    for parent in ["first", "second"] {
        let standard = d.path().join(parent).join("Fixture");
        fs::create_dir_all(standard.join("Sniffs/Category")).unwrap();
        fs::write(standard.join("Sniffs/Category/OneSniff.php"), b"inert").unwrap();
        history.push(standard);
    }
    let selected = query(d.path(), "fixture.Category.One", &history);
    let file = history[1]
        .join("Sniffs/Category/OneSniff.php")
        .canonicalize()
        .unwrap();
    assert_eq!(selected.selection, Selection::Sniffs(vec![file]));
    let explicit = query(
        d.path(),
        "./first/Fixture/Sniffs/Category/OneSniff.php",
        &[],
    );
    assert_eq!(explicit.remember, Some(history[0].canonicalize().unwrap()));
}

#[test]
fn internal_message_references_are_retained_and_reserved_standards_fail() {
    let d = tempfile::tempdir().unwrap();
    let internal = query(d.path(), "Internal.Tokenizer.Exception", &[]);
    assert_eq!(
        internal.selection,
        Selection::InternalMessage("Internal.Tokenizer.Exception".into())
    );
    let context = Context {
        cwd: d.path(),
        ruleset_dir: d.path(),
        roots: &[],
        history: &[],
    };
    assert!(matches!(
        references::locate("INTERNAL", &context),
        Err(references::Error::ReservedInternal)
    ));
    assert!(matches!(
        references::locate("internal.Tokenizer.Exception", &context),
        Err(references::Error::Missing(_))
    ));
}

#[test]
fn contexts_and_unsupported_paths_return_typed_errors() {
    let d = tempfile::tempdir().unwrap();
    let valid = Context {
        cwd: d.path(),
        ruleset_dir: d.path(),
        roots: &[],
        history: &[],
    };
    for reference in ["~/Fixture", "phar://Fixture", "bad\0name"] {
        assert!(matches!(
            references::locate(reference, &valid),
            Err(references::Error::Unsupported(_))
        ));
    }
    let invalid = Context {
        cwd: Path::new("relative"),
        ..valid
    };
    assert!(matches!(
        references::locate("Fixture", &invalid),
        Err(references::Error::Unsupported(_))
    ));
}

#[test]
fn traversal_depth_is_bounded_without_a_partial_selection() {
    let d = tempfile::tempdir().unwrap();
    let mut path = d.path().join("deep");
    for _ in 0..65 {
        path.push("d");
    }
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("OneSniff.php"), b"inert").unwrap();
    let context = Context {
        cwd: d.path(),
        ruleset_dir: d.path(),
        roots: &[],
        history: &[],
    };
    assert!(matches!(
        references::locate("./deep", &context),
        Err(references::Error::Limit)
    ));
}

#[cfg(unix)]
#[test]
/// Preserve the nested alias after dot-reference resolution canonicalizes its base.
fn directory_symlinks_follow_lexical_paths_and_cycles_fail_closed() {
    use std::os::unix::fs::symlink;
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join("physical")).unwrap();
    let entry = d.path().join("entry");
    symlink("physical", &entry).unwrap();
    let base = entry.as_path();
    fs::create_dir_all(base.join("category")).unwrap();
    fs::create_dir_all(base.join("target")).unwrap();
    fs::write(base.join("target/OneSniff.php"), b"inert").unwrap();
    symlink("../target", base.join("category/alias")).unwrap();
    let selected = query(base, "./category", &[]);
    assert_eq!(
        selected.selection,
        Selection::Sniffs(vec![
            base.join("category")
                .canonicalize()
                .unwrap()
                .join("alias/OneSniff.php")
        ])
    );
    symlink(".", base.join("category/loop")).unwrap();
    let context = Context {
        cwd: base,
        ruleset_dir: base,
        roots: &[],
        history: &[],
    };
    assert!(matches!(
        references::locate("./category", &context),
        Err(references::Error::Limit)
    ));
}

#[test]
fn lexical_trailing_dot_does_not_match_a_standard_directory_name() {
    let d = tempfile::tempdir().unwrap();
    let standard = d.path().join("vendor/Fixture");
    fs::create_dir_all(standard.join("Sniffs/Category")).unwrap();
    fs::write(standard.join("ruleset.xml"), b"<ruleset/>").unwrap();
    fs::write(standard.join("Sniffs/Category/OneSniff.php"), b"inert").unwrap();
    let dotted = standard.join(".");
    for (roots, history) in [(vec![dotted.clone()], vec![]), (vec![], vec![dotted])] {
        let context = Context {
            cwd: d.path(),
            ruleset_dir: d.path(),
            roots: &roots,
            history: &history,
        };
        assert!(matches!(
            references::locate("Fixture.Category.One", &context),
            Err(references::Error::Missing(_))
        ));
    }
}
