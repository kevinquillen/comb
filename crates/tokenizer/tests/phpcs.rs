use comb_tokenizer::phpcs::{self, Code};
use serde_json::{Value, json};

/// Decode compact oracle bytes without converting PHP source to text.
fn decode(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// Compare every retained token identity, boundary, content and scalar position.
#[test]
fn flat_tokens_match_actual_pinned_phpcs_fields() {
    let fixture: Value = serde_json::from_slice(include_bytes!(
        "../../../fixtures/tokenizer/flat-reference.json"
    ))
    .unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source = decode(case["source_hex"].as_str().unwrap());
        let eol = decode(case["eol_hex"].as_str().unwrap());
        let tokens = phpcs::tokenize(&source, &eol, case["tab_width"].as_u64().unwrap() as usize)
            .unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
        let actual = tokens
            .iter()
            .map(|token| {
                let code = match token.code {
                    Code::Native(n) => json!(n),
                    Code::Custom(s) => json!(s),
                };
                let mut fields = if token.code_first {
                    vec!["code", "type", "content"]
                } else {
                    vec!["type", "code", "content"]
                };
                fields.extend(["line", "column"]);
                if token.orig_content.is_some() {
                    fields.push("orig_content");
                }
                fields.extend(["length", "level", "conditions"]);
                let original = token
                    .orig_content
                    .map(|s| s.iter().map(|b| format!("{b:02x}")).collect::<String>());
                json!([
                    token.name,
                    code,
                    token
                        .content
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>(),
                    token.span.start,
                    token.span.end,
                    token.line,
                    token.column,
                    token.length,
                    fields,
                    original
                ])
            })
            .collect::<Vec<_>>();
        assert_eq!(json!(actual), case["tokens"], "{}", case["id"]);
    }
}

/// Original sources outside the explicit flat contract must fail visibly.
#[test]
fn mapping_contexts_annotations_and_bad_settings_are_explicit_errors() {
    let original: Value =
        serde_json::from_slice(include_bytes!("../../../fixtures/tokenizer/cases.json")).unwrap();
    let supported = [
        "empty",
        "inline-html",
        "open-only",
        "echo",
        "crlf",
        "unicode",
        "invalid-utf8",
        "no-final-newline",
        "bom",
        "mixed-tags",
    ];
    let mut rejected = 0;
    for case in original["cases"].as_array().unwrap() {
        if supported.contains(&case["id"].as_str().unwrap()) {
            continue;
        }
        let source = decode(case["source_hex"].as_str().unwrap());
        assert!(
            matches!(
                phpcs::tokenize(&source, b"\n", 0),
                Err(phpcs::Error::Unsupported { .. })
            ),
            "{}",
            case["id"]
        );
        rejected += 1;
    }
    assert_eq!(rejected, 12);
    assert!(matches!(
        phpcs::tokenize(b"", b"", 0),
        Err(phpcs::Error::Settings)
    ));
    assert!(matches!(
        phpcs::tokenize(b"", b"\n", 17),
        Err(phpcs::Error::Settings)
    ));
    for source in [
        b"<?php // @PHPCS:ignore".as_slice(),
        b"<?php /** docs */",
        b"<?php b'bytes'",
    ] {
        assert!(matches!(
            phpcs::tokenize(source, b"\n", 0),
            Err(phpcs::Error::Unsupported { .. })
        ));
    }
    assert!(matches!(
        phpcs::tokenize(b"<?php \0", b"\n", 0),
        Err(phpcs::Error::Raw(_))
    ));
}

/// Bounded arbitrary bytes must return complete original coverage or typed errors.
#[test]
fn flat_byte_boundaries_do_not_panic_or_return_partial_streams() {
    for value in 0..=255 {
        let source = [b"<?php ".as_slice(), &[value]].concat();
        if let Ok(tokens) = phpcs::tokenize(&source, b"\n", 4) {
            let mut reconstructed = Vec::new();
            for token in tokens {
                assert_eq!(token.span.start, reconstructed.len());
                reconstructed.extend_from_slice(token.orig_content.unwrap_or(&token.content));
                assert_eq!(token.span.end, reconstructed.len());
                assert!(token.line > 0 && token.column > 0);
            }
            assert_eq!(reconstructed, source);
        }
    }
}
