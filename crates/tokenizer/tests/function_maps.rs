use comb_tokenizer::phpcs::{
    Code,
    mapped::{self, Relationship},
};
use serde_json::{Value, json};

/// Decode compact trusted fixture bytes without normalizing source text.
fn decode(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
        .collect()
}

/// Retain every relationship value, including field presence, nulls and map order.
fn relation(value: &Relationship) -> Value {
    match value {
        Relationship::ParenthesisCloser(value) => json!(value),
        Relationship::NestedParenthesis(value) => json!(value),
        Relationship::ParenthesisOpener(value)
        | Relationship::ParenthesisOwner(value)
        | Relationship::BracketOpener(value)
        | Relationship::BracketCloser(value)
        | Relationship::ScopeCondition(value)
        | Relationship::ScopeOpener(value)
        | Relationship::ScopeCloser(value) => json!(value),
    }
}

/// Compare all mapped fields with actual pinned tokens, including the original rule fixture.
#[test]
fn function_and_call_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/function-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/function-reference.json"),
    );
}

/// Compare namespace/import fields against the unchanged pinned tokenizer APIs.
#[test]
fn namespaces_and_imports_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/namespace-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/namespace-reference.json"),
    );
}

/// Preserve closed docblock splits and every comment index field from actual PHP.
#[test]
fn docblocks_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/docblock-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/docblock-reference.json"),
    );
}

/// Check ordered lexical/mapped values and source reconstruction for one reviewed suite.
fn compare_fields(suite_bytes: &[u8], reference_bytes: &[u8]) {
    let suite: Value = serde_json::from_slice(suite_bytes).unwrap();
    let reference: Value = serde_json::from_slice(reference_bytes).unwrap();
    assert_eq!(
        suite["cases"].as_array().unwrap().len(),
        reference["cases"].as_array().unwrap().len()
    );
    for (case, expected) in suite["cases"]
        .as_array()
        .unwrap()
        .iter()
        .zip(reference["cases"].as_array().unwrap())
    {
        assert_eq!(case["id"], expected["id"]);
        let source = decode(case["source_hex"].as_str().unwrap());
        let eol = decode(case["eol_hex"].as_str().unwrap());
        let tokens = mapped::tokenize(&source, &eol, case["tab_width"].as_u64().unwrap() as usize)
            .unwrap_or_else(|e| panic!("{}: {e}", case["id"]));
        let mut actual = Vec::new();
        let mut lexical = Vec::new();
        let mut original = Vec::new();
        for (i, token) in tokens.iter().enumerate() {
            let t = &token.scalar;
            let code = match t.code {
                Code::Native(n) => json!(n),
                Code::Custom(s) => json!(s),
            };
            let hex = |v: &[u8]| v.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let identity = |content: &[u8]| {
                let mut fields = Vec::new();
                if let Some(comment) = &t.comment {
                    fields.push(json!(["content", hex(content)]));
                    fields.push(json!(["code", code]));
                    fields.push(json!(["type", t.name]));
                    fields.push(json!(["comment_opener", comment.opener]));
                    if let Some(tags) = &comment.tags {
                        fields.push(json!(["comment_tags", tags]));
                    }
                    fields.push(json!(["comment_closer", comment.closer]));
                } else {
                    if t.code_first {
                        fields.push(json!(["code", code]));
                    }
                    fields.push(json!(["type", t.name]));
                    if !t.code_first {
                        fields.push(json!(["code", code]));
                    }
                    fields.push(json!(["content", hex(content)]));
                }
                fields
            };
            lexical.push(json!([
                i,
                t.span.start,
                t.span.end,
                identity(&source[t.span.clone()])
            ]));
            let mut fields = identity(&t.content);
            fields.push(json!(["line", t.line]));
            fields.push(json!(["column", t.column]));
            if let Some(value) = t.orig_content {
                fields.push(json!(["orig_content", hex(value)]));
            }
            fields.push(json!(["length", t.length]));
            fields.extend(
                token
                    .relationships
                    .iter()
                    .map(|r| json!([r.name(), relation(r)])),
            );
            fields.push(json!(["level", token.level]));
            let conditions = token
                .conditions
                .iter()
                .map(|(i, code)| {
                    (
                        *i,
                        match code {
                            Code::Native(n) => json!(n),
                            Code::Custom(s) => json!(s),
                        },
                    )
                })
                .collect::<Vec<_>>();
            fields.push(json!(["conditions", conditions]));
            actual.push(json!([i, t.span.start, t.span.end, fields]));
            original.extend_from_slice(t.orig_content.unwrap_or(&t.content));
        }
        assert_eq!(original, source);
        assert_eq!(json!(lexical), expected["lexical"], "{}", case["id"]);
        assert_eq!(json!(actual), expected["mapped"], "{}", case["id"]);
    }
}

/// Unported grammar and malformed delimiters fail atomically instead of inventing maps.
#[test]
fn unsupported_mapping_grammar_and_incomplete_pairs_are_errors() {
    for source in [
        "<?php function f($x) {}",
        "<?php function () {}",
        "<?php function f() : string {}",
        "<?php function f();",
        "<?php function f() {",
        "<?php foo(",
        "<?php )",
        "<?php { echo 1; }",
        "<?php class Example {}",
        "<?php if ($x) {}",
        "<?php function f() { ?> text <?php }",
        "<?php /** phpcs:ignore Generic.Files.LineEndings */ foo();",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
}

/// Depth and cumulative map-entry bounds prevent unbounded nested-map allocation.
#[test]
fn mapping_limits_reject_excess_work_without_partial_tokens() {
    for (depth, accepted) in [(64, true), (65, false)] {
        let source = format!("<?php foo{}1{};", "(".repeat(depth), ")".repeat(depth));
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
        let functions = format!(
            "<?php {}echo 1;{}",
            "function f() {".repeat(depth),
            "}".repeat(depth)
        );
        assert_eq!(
            mapped::tokenize(functions.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
    let source = format!(
        "<?php {}{}1{};",
        "foo(".repeat(50),
        "1,".repeat(2100),
        ")".repeat(50)
    );
    assert!(mapped::tokenize(source.as_bytes(), b"\n", 0).is_err());
}

/// Unported namespace/import scopes, incomplete declarations and keyword forms fail closed.
#[test]
fn namespace_and_import_boundaries_reject_unported_contexts() {
    for source in [
        "<?php namespace App { echo 1; }",
        "<?php namespace { foo(); }",
        "<?php use Vendor\\Group\\{One, Two};",
        "<?php use function Vendor\\Group\\{one, two};",
        "<?php function f() { use Vendor\\Name; }",
        "<?php namespace App",
        "<?php use",
        "<?php use Vendor\\Name as;",
        "<?php use Vendor\\Name,;",
        "<?php use function;",
        "<?php use Vendor\\Name as Alias\\Name;",
        "<?php namespace App; /** phpcs:ignore */ foo();",
        "<?php \\true;",
        "<?php \\exit();",
        "<?php namespace App; class Example {}",
        "<?php foo(use Example;)",
        "<?php foo(namespace Example;)",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php namespace App;".as_slice(),
        b"<?php use Vendor\\Name;",
        b"<?php Vendor\\run();",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// Incomplete or directive-bearing comments fail atomically; docblock expansion is bounded.
#[test]
fn docblock_failures_and_cumulative_token_budget_are_explicit() {
    for source in [
        "<?php /**",
        "<?php /** Unclosed\n * text",
        "<?php /** @phpcs:disable */ echo 1;",
        "<?php /** PHPcs:ignore */ echo 1;",
        "<?php /** @ text @later */",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for (count, accepted) in [(50_000, true), (50_001, false)] {
        let source = format!("<?php {}", "/***/ ".repeat(count));
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
    let source = format!("<?php /**\n{} */", " * @tag text\n".repeat(25_000));
    assert!(mapped::tokenize(source.as_bytes(), b"\n", 0).is_err());
    assert!(comb_tokenizer::phpcs::tokenize(b"<?php /** docs */", b"\n", 0).is_err());
}

/// Docblock-looking inline HTML stays inline HTML instead of acquiring comment metadata.
#[test]
fn docblock_admission_requires_a_php_comment_token() {
    let source = b"/** text */<?php echo 1;";
    let tokens = mapped::tokenize(source, b"\n", 0).unwrap();
    assert_eq!(tokens[0].scalar.name, "T_INLINE_HTML");
    assert!(tokens[0].scalar.comment.is_none());
    assert_eq!(tokens[0].scalar.content.as_ref(), b"/** text */");
}
