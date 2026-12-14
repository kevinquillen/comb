use comb_tokenizer::{Error, lex};

/// The pinned PHP oracle reports short_open_tag=1 and recognizes short PHP tags.
#[test]
fn short_tags_follow_the_observed_oracle_setting() {
    let stream = lex(b"<? echo 1;\n").unwrap();
    assert_eq!(
        stream.tokens()[0].kind,
        comb_tokenizer::RawKind::ShortOpenTag
    );
    assert_eq!(stream.content(0), Some(b"<?".as_slice()));
}

/// Every seed is exercised, including incomplete PHP and the full mapper's depth case.
#[test]
fn original_oracle_corpus_is_lossless_without_php() {
    let suite: serde_json::Value =
        serde_json::from_slice(include_bytes!("../../../fixtures/tokenizer/cases.json")).unwrap();
    let cases = suite["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 22);
    for case in cases {
        let source = case["source_hex"]
            .as_str()
            .unwrap()
            .as_bytes()
            .chunks_exact(2)
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect::<Vec<_>>();
        let stream = lex(&source).unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
        let mut reconstructed = Vec::new();
        let mut cursor = 0;
        for (index, token) in stream.tokens().iter().enumerate() {
            assert_eq!(token.span.start, cursor);
            assert!(token.span.end <= source.len());
            reconstructed.extend_from_slice(stream.content(index).unwrap());
            cursor = token.span.end;
        }
        assert_eq!(cursor, source.len());
        assert_eq!(reconstructed, source);
        assert_eq!(stream.source(), source);
        assert!(stream.content(usize::MAX).is_none());
    }
}

/// Unknown byte errors retain the original backend cause and never return a stream.
#[test]
fn raw_errors_preserve_byte_offsets_and_sources() {
    let error = lex(b"<?php \0").unwrap_err();
    assert!(matches!(error, Error::Syntax { byte: 6, .. }));
    assert!(std::error::Error::source(&error).is_some());
    assert!(!error.to_string().contains("\0"));
}

/// Single-byte suffixes and truncations must terminate with valid coverage or an error.
#[test]
fn arbitrary_bytes_and_truncated_literals_do_not_panic() {
    for byte in 0..=255 {
        let source = [b"<?php ".as_slice(), &[byte]].concat();
        if let Ok(stream) = lex(&source) {
            let total: usize = (0..stream.tokens().len())
                .map(|index| stream.content(index).unwrap().len())
                .sum();
            assert_eq!(total, source.len());
        }
    }
    let source = b"<?php $a = \"hello {$user->name}\"; /* comment */ ?> tail";
    for end in 0..=source.len() {
        if let Ok(stream) = lex(&source[..end]) {
            assert_eq!(stream.source(), &source[..end]);
        }
    }
}
