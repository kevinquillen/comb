//! Closed docblock splitting translated from pinned PHPCS 4.0.4 Comment.php.
//! Squiz/PHPCSStandards BSD-3-Clause attribution is retained in THIRD_PARTY_NOTICES.md
//! and compatibility/oracle/PHPCS-LICENSE.txt.
use super::{Code, Comment, Error, Token};
use std::ops::Range;

type Identity = (&'static str, &'static str);
const OPEN: Identity = ("T_DOC_COMMENT_OPEN_TAG", "PHPCS_T_DOC_COMMENT_OPEN_TAG");
const CLOSE: Identity = ("T_DOC_COMMENT_CLOSE_TAG", "PHPCS_T_DOC_COMMENT_CLOSE_TAG");
const SPACE: Identity = ("T_DOC_COMMENT_WHITESPACE", "PHPCS_T_DOC_COMMENT_WHITESPACE");
const STAR: Identity = ("T_DOC_COMMENT_STAR", "PHPCS_T_DOC_COMMENT_STAR");
const TAG: Identity = ("T_DOC_COMMENT_TAG", "PHPCS_T_DOC_COMMENT_TAG");
const TEXT: Identity = ("T_DOC_COMMENT_STRING", "PHPCS_T_DOC_COMMENT_STRING");

/// Append original-byte docblock pieces with complete lexical indexes.
///
/// Only closed, annotation-free comments are admitted. `budget` bounds generated
/// pieces across the input; exhaustion is a positioned error with no public partial
/// stream. The upstream unanchored tag search can change bytes after a bare @;
/// that non-lossless case is rejected. Line/column and display transformation run later.
pub(super) fn append<'a>(
    tokens: &mut Vec<Token<'a>>,
    source: &'a [u8],
    span: Range<usize>,
    eol: &[u8],
    budget: usize,
) -> Result<usize, Error> {
    let bytes = &source[span.clone()];
    let invalid = || Error::Unsupported { byte: span.start };
    if !bytes.ends_with(b"*/") || bytes.windows(6).any(|b| b.eq_ignore_ascii_case(b"phpcs:")) {
        return Err(invalid());
    }
    let leading = bytes
        .iter()
        .take_while(|b| matches!(b, b'/' | b'*'))
        .count();
    let opening = if leading == bytes.len() {
        bytes.len() - 2
    } else {
        leading
    };
    let ending = if leading == bytes.len() {
        2
    } else {
        bytes
            .iter()
            .rev()
            .take_while(|b| matches!(b, b'/' | b'*'))
            .count()
    };
    let first = tokens.len();
    let limit = first.saturating_add(budget);
    let mut tags = Vec::new();
    push(
        tokens,
        source,
        span.start..span.start + opening,
        OPEN,
        limit,
    )?;
    let mut cursor = span.start + opening;
    let end = span.end - ending;
    let mut line = 0;
    while cursor < end {
        let newline = source[cursor..end]
            .windows(eol.len())
            .position(|b| b == eol);
        let text_end = newline.map_or(end, |offset| cursor + offset);
        let line_end = if newline.is_some() {
            text_end + eol.len()
        } else {
            end
        };
        padding(tokens, source, &mut cursor, line_end, limit)?;
        if cursor == line_end {
            break;
        }
        if line > 0 && source[cursor] == b'*' {
            push(tokens, source, cursor..cursor + 1, STAR, limit)?;
            cursor += 1;
        }
        padding(tokens, source, &mut cursor, line_end, limit)?;
        if cursor < line_end && source[cursor] == b'@' {
            let tag_end = source[cursor..line_end]
                .iter()
                .position(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c))
                .map_or(line_end, |offset| cursor + offset);
            if tag_end == cursor + 1
                && source[cursor + 1..line_end].windows(2).any(|pair| {
                    pair[0] == b'@'
                        && !matches!(pair[1], b' ' | b'\t' | b'\r' | b'\n' | 0x0b | 0x0c)
                })
            {
                return Err(Error::Unsupported { byte: cursor });
            }
            if tag_end > cursor + 1 {
                tags.push(tokens.len());
                push(tokens, source, cursor..tag_end, TAG, limit)?;
                cursor = tag_end;
                padding(tokens, source, &mut cursor, line_end, limit)?;
            }
        }
        if cursor < text_end {
            push(tokens, source, cursor..text_end, TEXT, limit)?;
        }
        if text_end != line_end {
            push(tokens, source, text_end..line_end, SPACE, limit)?;
        }
        cursor = line_end;
        line += 1;
    }
    push(tokens, source, end..span.end, CLOSE, limit)?;
    let closer = tokens.len() - 1;
    for token in &mut tokens[first..] {
        token.comment = Some(Comment {
            opener: first,
            closer,
            tags: None,
        });
    }
    tokens[first].comment.as_mut().ok_or_else(invalid)?.tags = Some(tags);
    Ok(tokens.len() - first)
}

/// Collect only horizontal ASCII padding, matching Comment.php collectWhitespace.
fn padding<'a>(
    tokens: &mut Vec<Token<'a>>,
    source: &'a [u8],
    cursor: &mut usize,
    end: usize,
    limit: usize,
) -> Result<(), Error> {
    let start = *cursor;
    while *cursor < end && matches!(source[*cursor], b' ' | b'\t') {
        *cursor += 1;
    }
    if *cursor != start {
        push(tokens, source, start..*cursor, SPACE, limit)?;
    }
    Ok(())
}

/// Borrow one exact source span without positional transforms or unbounded expansion.
fn push<'a>(
    tokens: &mut Vec<Token<'a>>,
    source: &'a [u8],
    span: Range<usize>,
    identity: Identity,
    limit: usize,
) -> Result<(), Error> {
    if tokens.len() >= limit {
        return Err(Error::Unsupported { byte: span.start });
    }
    super::append(
        tokens,
        source,
        span,
        identity.0,
        Code::Custom(identity.1),
        true,
    );
    Ok(())
}
