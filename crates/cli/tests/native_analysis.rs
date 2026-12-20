use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Run a real native binary from a disposable package with no PHP on PATH.
fn package() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let source = Path::new(env!("CARGO_BIN_EXE_phpcs"));
    let d = tempfile::tempdir_in(source.parent().unwrap()).unwrap();
    let root = d.path().join("native package");
    fs::create_dir_all(root.join("bin")).unwrap();
    let bin = root
        .join("bin")
        .join(format!("phpcs{}", std::env::consts::EXE_SUFFIX));
    fs::hard_link(source, &bin).unwrap();
    (d, root, bin)
}

/// Real Runner snapshots cover settings, nested XML, empty sources and file deduplication.
#[test]
fn quiet_native_cli_matches_pinned_runner_reports_without_php() {
    let suite: Value =
        serde_json::from_slice(include_bytes!("../../../fixtures/engine/native-cli.json")).unwrap();
    let reference: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/engine/native-cli-reference.json"
    ))
    .unwrap();
    assert_eq!(suite["upstream_commit"], reference["upstream_commit"]);
    assert_eq!(
        suite["cases"].as_array().unwrap().len(),
        reference["results"].as_array().unwrap().len()
    );
    for (case, expected) in suite["cases"]
        .as_array()
        .unwrap()
        .iter()
        .zip(reference["results"].as_array().unwrap())
    {
        let (_d, root, bin) = package();
        assert_eq!(case["id"], expected["id"]);
        let property = format!(
            "<properties><property name='eolChar' value='{}'/></properties>",
            case["eol"].as_str().unwrap()
        );
        let rule = if case["nested"] == true {
            fs::write(root.join("child.xml"),"<ruleset><rule ref='Generic.Files.LineEndings'><properties><property name='eolChar' value='\\n'/></properties></rule></ruleset>").unwrap();
            format!("<rule ref='./child.xml'>{property}</rule>")
        } else {
            format!("<rule ref='Generic.Files.LineEndings'>{property}</rule>")
        };
        let mut files = Vec::new();
        for (i, source) in case["sources"].as_array().unwrap().iter().enumerate() {
            let name = format!("source-{i}.php");
            fs::write(root.join(&name), source.as_str().unwrap()).unwrap();
            files.push(name);
        }
        let defaults = if case["xml_files"] == true {
            files
                .iter()
                .map(|f| format!("<file>{f}</file>"))
                .collect::<String>()
        } else {
            String::new()
        };
        let xml = format!("<ruleset>{rule}{defaults}</ruleset>");
        fs::write(root.join("rules.xml"), &xml).unwrap();
        let mut args = vec![
            "-q".into(),
            "--report=json".into(),
            "--no-cache".into(),
            "--standard=rules.xml".into(),
        ];
        if case["xml_files"] != true {
            args.extend(files.clone());
        }
        if case["duplicate"] == true {
            args.push(files[0].clone());
        }
        let output = Command::new(&bin)
            .args(&args)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            expected["exit_code"].as_i64().map(|c| c as i32),
            "{case}: {output:?}"
        );
        assert!(output.stderr.is_empty(), "{output:?}");
        let mut actual: Value = serde_json::from_slice(&output.stdout).unwrap();
        let entries = actual["files"].as_object_mut().unwrap();
        for file in &files {
            let path = root.join(file).canonicalize().unwrap();
            let data = entries.remove(path.to_str().unwrap()).unwrap();
            entries.insert(format!("@FIXTURE@/{file}"), data);
        }
        assert_eq!(actual, expected["report"], "{case}");
        assert_eq!(fs::read(root.join("rules.xml")).unwrap(), xml.as_bytes());
        for (file, source) in files.iter().zip(case["sources"].as_array().unwrap()) {
            assert_eq!(
                fs::read(root.join(file)).unwrap(),
                source.as_str().unwrap().as_bytes()
            );
        }
        assert!(!root.join("CodeSniffer.conf").exists());
    }
}

/// Unsupported runtime and later source failures must emit no partial JSON or execute PHP.
#[test]
fn unsupported_profiles_fail_closed_without_partial_reports_or_extensions() {
    let (_d, root, bin) = package();
    fs::write(
        root.join("rules.xml"),
        "<ruleset><rule ref='Generic.Files.LineEndings'/></ruleset>",
    )
    .unwrap();
    fs::write(
        root.join("good.php"),
        "<?php\n/** @file Supported input. */\n$a = [1]; echo $a[0];\n",
    )
    .unwrap();
    fs::write(root.join("bad.php"), "<?php interface Example {}\n").unwrap();
    fs::write(
        root.join("annotation.php"),
        "<?php // phpcs:ignorefile\necho 1;\n",
    )
    .unwrap();
    fs::write(
        root.join("doc-annotation.php"),
        "<?php /** @phpcs:disable */ echo 1;\n",
    )
    .unwrap();
    fs::write(root.join("doc-unclosed.php"), "<?php /** Unclosed").unwrap();
    fs::write(root.join("array-unclosed.php"), "<?php $a = [1;").unwrap();
    fs::write(root.join("array-destructure.php"), "<?php [$a] = $value;").unwrap();
    fs::write(
        root.join("signature-incomplete.php"),
        "<?php function f(int $n): {}",
    )
    .unwrap();
    fs::write(
        root.join("signature-marker.php"),
        "<?php function f() { ?Thing; }",
    )
    .unwrap();
    fs::write(root.join("conditional-orphan.php"), "<?php else {}").unwrap();
    fs::write(
        root.join("conditional-unbraced.php"),
        "<?php if ($x) echo 1;",
    )
    .unwrap();
    for extra in [
        vec!["--cache"],
        vec!["--parallel=2"],
        vec!["--tab-width=4"],
        vec!["--severity=1"],
        vec!["--runtime-set", "ignore_errors_on_exit", "1"],
        vec!["bad.php"],
        vec!["annotation.php"],
        vec!["doc-annotation.php"],
        vec!["doc-unclosed.php"],
        vec!["array-unclosed.php"],
        vec!["array-destructure.php"],
        vec!["signature-incomplete.php"],
        vec!["signature-marker.php"],
        vec!["conditional-orphan.php"],
        vec!["conditional-unbraced.php"],
        vec!["."],
    ] {
        let output = Command::new(&bin)
            .args(["-q", "--report=json", "--standard=rules.xml", "good.php"])
            .args(&extra)
            .current_dir(&root)
            .env("PATH", &root)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(16), "{extra:?}: {output:?}");
        assert!(output.stdout.is_empty(), "{extra:?}");
        assert!(!output.stderr.is_empty());
    }
    let output = Command::new(&bin)
        .args(["-q", "--report=full", "--standard=rules.xml", "good.php"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("quiet JSON"));
    fs::create_dir_all(root.join("src/Standards/Generic/Sniffs/Files")).unwrap();
    fs::write(
        root.join("src/Standards/Generic/ruleset.xml"),
        "<ruleset name='Generic'/>",
    )
    .unwrap();
    let php = b"<?php file_put_contents('extension-ran','unexpected');";
    fs::write(
        root.join("src/Standards/Generic/Sniffs/Files/LineEndingsSniff.php"),
        php,
    )
    .unwrap();
    let output = Command::new(&bin)
        .args(["-q", "--report=json", "--standard=rules.xml", "good.php"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("physical PHP sniff execution"));
    assert!(!root.join("extension-ran").exists());
}

/// An empty supported registry remains a configuration error, not a clean report.
#[test]
fn quiet_json_with_no_sniffs_reports_the_upstream_error() {
    let (_d, root, bin) = package();
    fs::write(root.join("rules.xml"), "<ruleset/>").unwrap();
    fs::write(root.join("good.php"), "<?php\necho 1;\n").unwrap();
    let output = Command::new(&bin)
        .args(["-q", "--report=json", "--standard=rules.xml", "good.php"])
        .current_dir(&root)
        .env("PATH", &root)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(16));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("ERROR: No sniffs were registered."));
}
