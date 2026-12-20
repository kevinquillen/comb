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

/// Compare named class/trait identities and nested scope conditions with actual PHPCS.
#[test]
fn class_and_trait_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/class-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/class-reference.json"),
    );
}

/// Compare lexical/mapped array identities and complete delimiter relationships with PHPCS.
#[test]
fn array_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/array-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/array-reference.json"),
    );
}

/// Compare admitted property/constant types and defaults with actual PHPCS fields.
#[test]
fn member_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/member-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/member-reference.json"),
    );
}

/// Compare ordinary named signatures, nullable type fields and return statements with PHPCS.
#[test]
fn signature_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/signature-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/signature-reference.json"),
    );
}

/// Compare braced conditional owners/scopes and predicate token identities with PHPCS.
#[test]
fn conditional_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/conditional-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/conditional-reference.json"),
    );
}

/// Compare admitted arithmetic, coalescing and static access with actual PHPCS fields.
#[test]
fn expression_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/expression-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/expression-reference.json"),
    );
}

/// Compare named construction and throw fields, including contextual class names, with PHP.
#[test]
fn construction_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/construction-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/construction-reference.json"),
    );
}

/// Compare current and legacy cast fields without executing the source.
#[test]
fn cast_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/cast-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/cast-reference.json"),
    );
}

/// Compare global/loading/path tokens as data, without resolving magic constants or includes.
#[test]
fn loading_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/loading-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/loading-reference.json"),
    );
}

/// Compare ordinary operator and expression-reference fields against actual PHPCS.
#[test]
fn operator_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/operator-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/operator-reference.json"),
    );
}

/// Compare braced foreach owners/scopes, reference targets and body control tokens with PHP.
#[test]
fn iteration_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/iteration-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/iteration-reference.json"),
    );
}

/// Compare empty/isset/unset owners and nesting without evaluating operands or bindings.
#[test]
fn construct_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/construct-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/construct-reference.json"),
    );
}

/// Compare flat compound/contextual type fields while retaining original lexical operators.
#[test]
fn type_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/type-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/type-reference.json"),
    );
}

/// Compare ordinary closures with distinct lexical/mapped identities and condition codes.
#[test]
fn closure_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/closure-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/closure-reference.json"),
    );
}

/// Compare variadic declarations, unpacking and first-class callable token fields with PHP.
#[test]
fn ellipsis_maps_match_pinned_upstream_fields() {
    compare_fields(
        include_bytes!("../../../fixtures/tokenizer/ellipsis-cases.json"),
        include_bytes!("../../../fixtures/tokenizer/ellipsis-reference.json"),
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
            let hex = |v: &[u8]| v.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let identity = |content: &[u8], lexical: bool| {
                let (name, code) = if lexical {
                    token.lexical_identity.unwrap_or((t.name, t.code))
                } else {
                    (t.name, t.code)
                };
                let code = match code {
                    Code::Native(n) => json!(n),
                    Code::Custom(s) => json!(s),
                };
                let mut fields = Vec::new();
                if let Some(comment) = &t.comment {
                    fields.push(json!(["content", hex(content)]));
                    fields.push(json!(["code", code]));
                    fields.push(json!(["type", name]));
                    fields.push(json!(["comment_opener", comment.opener]));
                    if let Some(tags) = &comment.tags {
                        fields.push(json!(["comment_tags", tags]));
                    }
                    fields.push(json!(["comment_closer", comment.closer]));
                } else if t.content_first {
                    fields.push(json!(["content", hex(content)]));
                    fields.push(json!(["code", code]));
                    fields.push(json!(["type", name]));
                } else {
                    if t.code_first {
                        fields.push(json!(["code", code]));
                    }
                    fields.push(json!(["type", name]));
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
                identity(&source[t.span.clone()], true)
            ]));
            let mut fields = identity(&t.content, false);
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
        "<?php function f((A&B)|C $x) {}",
        "<?php function () use ($x) {}",
        "<?php function f() : (A&B)|C {}",
        "<?php function f();",
        "<?php function f() {",
        "<?php foo(",
        "<?php )",
        "<?php { echo 1; }",
        "<?php interface Example {}",
        "<?php while ($x) {}",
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
        "<?php namespace App; interface Example {}",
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

/// Unported class members, malformed headers and modifier contexts fail without partial maps.
#[test]
fn class_and_trait_boundaries_reject_unported_contexts() {
    for source in [
        "<?php class {}",
        "<?php class Example",
        "<?php class Example {",
        "<?php trait {}",
        "<?php class Example extends {}",
        "<?php class Example implements {}",
        "<?php class Example extends First, Second {}",
        "<?php trait Example extends Base {}",
        "<?php class Example implements First, {}",
        "<?php class Example { public (A&B)|C $x; }",
        "<?php class Example { public int $x { get; } }",
        "<?php class Example { use SomeTrait; }",
        "<?php class Example { abstract public function f(); }",
        "<?php class Example { function f(&$x) {} }",
        "<?php class Example { function f(): (A&B)|C {} }",
        "<?php new class {};",
        "<?php interface Example {}",
        "<?php enum Example {}",
        "<?php static();",
        "<?php public function f() {}",
        "<?php public class Example {}",
        "<?php readonly function f() {}",
        "<?php class Example { readonly function f() {} }",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php class Example {}".as_slice(),
        b"<?php trait Example {}",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// The existing active-scope bound applies equally to class and function nesting.
#[test]
fn mixed_class_function_nesting_respects_mapping_limits() {
    for (count, accepted) in [(31, true), (32, false)] {
        let source = format!(
            "<?php {}function f() {{}}{}",
            "function f(){class C{".repeat(count),
            "}}".repeat(count)
        );
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
}

/// Unported array contexts and malformed/mixed delimiter pairs fail atomically.
#[test]
fn array_boundaries_reject_unported_contexts_and_incomplete_pairs() {
    for source in [
        "<?php $a = [1;",
        "<?php $a = array(1;",
        "<?php $a = [(1]);",
        "<?php $a = array([1)];",
        "<?php [$a,$b] = $value;",
        "<?php list($a) = $value;",
        "<?php $a = [...];",
        "<?php function f((A&B)|C $a) {}",
        "<?php class Example { public (A&B)|C $a; }",
        "<?php $o->array();",
        "<?php $o->true();",
        "<?php $o->null();",
        "<?php function false() {}",
        "<?php $a{0};",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php $a = [];".as_slice(),
        b"<?php array();",
        b"<?php echo true;",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// Square-bracket expansion shares the established active-depth limit.
#[test]
fn array_bracket_depth_is_bounded() {
    for (depth, accepted) in [(64, true), (65, false)] {
        let source = format!("<?php $a = {}1{};", "[".repeat(depth), "]".repeat(depth));
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
}

/// More complex member syntax and unsupported initializer execution contexts fail closed.
#[test]
fn member_boundaries_reject_unported_forms() {
    for source in [
        "<?php class C { public (A&B)|C $x; }",
        "<?php class C { public ?int|string $x; }",
        "<?php class C { public int $x { get; } }",
        "<?php class C { const int X = 1; }",
        "<?php class C { const X; }",
        "<?php class C { const X = ; }",
        "<?php class C { public $x = ; }",
        "<?php class C { public $x = foo(); }",
        "<?php class C { public $x = $other; }",
        "<?php class C { final $x; }",
        "<?php class C { static const X = 1; }",
        "<?php class C { function __construct(public $x) {} }",
        "<?php const X = 1;",
        "<?php class C { $x = 1; }",
        "<?php class C { use Helper; }",
        "<?php class C { public int $x,; }",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
}

/// Unported signature operators, promotion and stray type markers fail atomically.
#[test]
fn signature_boundaries_reject_unported_forms() {
    for source in [
        "<?php function f((A&B)|C $x) {}",
        "<?php function f(A&B|C $x) {}",
        "<?php function f(&$x) {}",
        "<?php function f(&...$x) {}",
        "<?php function &f() {}",
        "<?php function f(public int $x) {}",
        "<?php function f(int) {}",
        "<?php function f(? $x) {}",
        "<?php function f($x = ) {}",
        "<?php function f($x = foo()) {}",
        "<?php function f(): {}",
        "<?php function f(): (A&B)|C {}",
        "<?php function f(): ?A|B {}",
        "<?php function f(): int;",
        "<?php function f() { return $x ? 1 : 2; }",
        "<?php label: echo 1;",
        "<?php $x = ?Thing;",
        "<?php function f($x $y) {}",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
}

/// Other conditional spellings, orphan branches and unported control structures fail closed.
#[test]
fn conditional_boundaries_reject_unported_forms() {
    for source in [
        "<?php if ($x) echo 1;",
        "<?php if ($x): echo 1; endif;",
        "<?php if ($x) {} else if ($y) {}",
        "<?php else {}",
        "<?php elseif ($x) {}",
        "<?php if () {}",
        "<?php if ($x) {",
        "<?php if ($x) {} else {} else {}",
        "<?php function f() {} else {}",
        "<?php while ($x) {}",
        "<?php switch ($x) {}",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    assert!(comb_tokenizer::phpcs::tokenize(b"<?php if ($x) {}", b"\n", 0).is_err());
}

/// More general access/default grammar stays outside the admitted expression profile.
#[test]
fn expression_boundaries_reject_unported_forms() {
    for source in [
        "<?php Foo::{$name}();",
        "<?php Foo::true;",
        "<?php Foo::null;",
        "<?php Foo::1;",
        "<?php (foo())::run();",
        "<?php Foo::;",
        "<?php function f(): (A&B)|C {}",
        "<?php function f($x = 1 + 2) {}",
        "<?php class C { const X = Foo::VALUE; }",
        "<?php class C { public $x = -1; }",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php Foo::run();".as_slice(),
        b"<?php $x = 1 * 2;",
        b"<?php $a ?? null;",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// Reject anonymous/dynamic constructors, unsupported keyword names and declaration defaults.
#[test]
fn construction_boundaries_fail_closed() {
    for source in [
        "<?php new;",
        "<?php new",
        "<?php new class {};",
        "<?php new readonly class {};",
        "<?php new $class();",
        "<?php new (factory())();",
        "<?php new Foo::CLASS;",
        "<?php new true;",
        "<?php new null;",
        "<?php new public;",
        "<?php function f($x = new C()) {}",
        "<?php class C { public $x = new C(); }",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [b"<?php new C();".as_slice(), b"<?php throw $e;"] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// Fail closed where Mago's cast tokenization differs from the pinned PHP version.
#[test]
fn cast_boundaries_fail_closed() {
    for source in [
        "<?php $x = (\nint\n) $v;",
        "<?php $x = (i n t) $v;",
        "<?php $x = (\rvoid) $v;",
        "<?php $x = (\u{000b}int) $v;",
        "<?php $x = (\u{000c}int) $v;",
        "<?php $x = b'bytes';",
        "<?php $x = B\"bytes\";",
        "<?php function f($x = (int) 1) {}",
        "<?php class C { public $x = (array) []; }",
        "<?php $x = (int",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    assert!(comb_tokenizer::phpcs::tokenize(b"<?php (int) $v;", b"\n", 0).is_err());
}

/// Reject dynamic globals, missing loading operands, contextual names and wider defaults.
#[test]
fn loading_boundaries_fail_closed() {
    for source in [
        "<?php global;",
        "<?php global $a",
        "<?php global $a,;",
        "<?php global name;",
        "<?php global $$name;",
        "<?php global ${name};",
        "<?php global $a = 1;",
        "<?php require;",
        "<?php include;",
        "<?php require();",
        "<?php include_once( /* none */ );",
        "<?php Foo::global;",
        "<?php function __FILE__() {}",
        "<?php function f($x = __DIR__) {}",
        "<?php class C { public $x = 'a' . 'b'; }",
        "<?php __PROPERTY__;",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php global $a;".as_slice(),
        b"<?php require 'file';",
        b"<?php __DIR__;",
        b"<?php 'a' . 'b';",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// Keep DNF/ref signatures, pipe expressions, operator defaults and keyword names explicit.
#[test]
fn operator_boundaries_fail_closed() {
    for source in [
        "<?php function f((A&B)|C $x) {}",
        "<?php function f(A&B|C $x) {}",
        "<?php function &f() {}",
        "<?php function f(&$x) {}",
        "<?php class C { public (A&B)|C $x; }",
        "<?php function f(): (A&B)|C {}",
        "<?php function f($x = 1 | 2) {}",
        "<?php class C { const X = 1 << 2; }",
        "<?php $x |> f();",
        "<?php Foo::and;",
        "<?php $o->instanceof();",
        "<?php function and() {}",
        "<?php [$a] = $b;",
        "<?php $a = [...];",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php $a ??= 1;".as_slice(),
        b"<?php $a & $b;",
        b"<?php $x instanceof A;",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}

/// Reject non-braced iteration, dynamic/destructured targets and malformed headers.
#[test]
fn iteration_boundaries_fail_closed() {
    for source in [
        "<?php foreach ($a as $b) echo $b;",
        "<?php foreach ($a as $b): echo $b; endforeach;",
        "<?php foreach ($a as [$b]) {}",
        "<?php foreach ($a as list($b)) {}",
        "<?php foreach ($a as $o->p) {}",
        "<?php foreach ($a as $b[0]) {}",
        "<?php foreach ($a as $$b) {}",
        "<?php foreach ($a as &$k => $v) {}",
        "<?php foreach ($a $b) {}",
        "<?php foreach (as $b) {}",
        "<?php foreach ($a as) {}",
        "<?php foreach ($a as $b, $c) {}",
        "<?php foreach ($a as $b as $c) {}",
        "<?php foreach ($a as $b) {",
        "<?php foreach ($a as $b {}",
        "<?php $o->as();",
        "<?php Foo::foreach();",
        "<?php function continue() {}",
        "<?php for (;;) {}",
        "<?php while ($a) {}",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    assert!(comb_tokenizer::phpcs::tokenize(b"<?php foreach ($a as $b) {}", b"\n", 0).is_err());
    for (depth, accepted) in [(64, true), (65, false)] {
        let source = format!(
            "<?php {}{}",
            "foreach ($a as $b) {".repeat(depth),
            "}".repeat(depth)
        );
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
}

/// Reject missing/empty construct arguments, unported names/defaults and excess nesting.
#[test]
fn construct_boundaries_fail_closed() {
    for source in [
        "<?php empty();",
        "<?php isset();",
        "<?php unset();",
        "<?php empty /* none */ ( /* none */ );",
        "<?php empty $a;",
        "<?php isset $a;",
        "<?php unset $a;",
        "<?php empty($a;",
        "<?php isset(($a];",
        "<?php Foo::isset();",
        "<?php $o->empty();",
        "<?php function unset() {}",
        "<?php function f($x = empty($a)) {}",
        "<?php empty(fn() => 1);",
        "<?php eval($a);",
        "<?php exit($a);",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [
        b"<?php empty($a);".as_slice(),
        b"<?php isset($a);",
        b"<?php unset($a);",
    ] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
    for (depth, accepted) in [(64, true), (65, false)] {
        let source = format!("<?php {}$a{};", "empty(".repeat(depth), ")".repeat(depth));
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
}

/// Reject DNF, ambiguous reference declarations, mixed operators and incomplete type lists.
#[test]
fn type_boundaries_fail_closed() {
    for source in [
        "<?php function f((A&B)|C $x) {}",
        "<?php class C { public (A&B)|D $x; }",
        "<?php function f(A|B&C $x) {}",
        "<?php function f(?A|B $x) {}",
        "<?php function f(A| $x) {}",
        "<?php function f(A& $x) {}",
        "<?php function f(|A $x) {}",
        "<?php function f(A||B $x) {}",
        "<?php function f(A|B &$x) {}",
        "<?php function f(A|B &...$x) {}",
        "<?php function &f(): A|B {}",
        "<?php class C { const A|B X = 1; }",
        "<?php function f(): A| {}",
        "<?php function f(): (A&B)|C {}",
        "<?php callable();",
        "<?php Foo::callable();",
        "<?php function callable() {}",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    assert!(comb_tokenizer::phpcs::tokenize(b"<?php function f(A|B $x) {}", b"\n", 0).is_err());
}

/// Retain explicit rejection for captures, ref/variadic/arrow forms and malformed closures.
#[test]
fn closure_boundaries_fail_closed() {
    for source in [
        "<?php $f = function() use ($x) {};",
        "<?php $f = function() use (&$x) {};",
        "<?php $f = function &() {};",
        "<?php $f = function(&$x) {};",
        "<?php $f = function(&...$x) {};",
        "<?php $f = fn($x) => $x;",
        "<?php $f = function(): (A&B)|C {};",
        "<?php $f = function();",
        "<?php $f = function() {",
        "<?php $f = function($x {};",
        "<?php $o->function() {};",
        "<?php $o->static function() {};",
        "<?php Foo::function() {};",
        "<?php class C { public function() {} }",
        "<?php function f($x = function() {}) {}",
        "<?php class C { public $x = function() {}; }",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    assert!(comb_tokenizer::phpcs::tokenize(b"<?php $f = function() {};", b"\n", 0).is_err());
    for (depth, accepted) in [(64, true), (65, false)] {
        let source = format!(
            "<?php {}{}",
            "$f = function() {".repeat(depth),
            "};".repeat(depth)
        );
        assert_eq!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_ok(),
            accepted
        );
    }
}

/// Reject references, non-final/defaulted variadics and unsupported ellipsis positions.
#[test]
fn ellipsis_boundaries_fail_closed() {
    for source in [
        "<?php function f(&...$xs) {}",
        "<?php function f(A &...$xs) {}",
        "<?php function f(...$xs, $y) {}",
        "<?php function f(...$xs = []) {}",
        "<?php function f(...) {}",
        "<?php function f(A ...) {}",
        "<?php $f = function(&...$xs) {};",
        "<?php $x = ...$xs;",
        "<?php $x = [...];",
        "<?php f(..., 1);",
        "<?php f($x, ...);",
        "<?php $a[...$x];",
        "<?php function f($x = [...$a]) {}",
        "<?php class C { public ...$xs; }",
        "<?php class C { const XS = [...$a]; }",
        "<?php f(name: ...$a);",
    ] {
        assert!(
            mapped::tokenize(source.as_bytes(), b"\n", 0).is_err(),
            "{source}"
        );
    }
    for source in [b"<?php f(...$xs);".as_slice(), b"<?php $x = [...$xs];"] {
        assert!(comb_tokenizer::phpcs::tokenize(source, b"\n", 0).is_err());
    }
}
