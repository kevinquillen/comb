//! Native raw PHP lexing over borrowed source bytes.
//!
//! This layer retains every byte and validates contiguous original-byte ranges.
//! Raw kinds belong to the pinned Mago lexer. PHPCS code/name adaptation, token
//! relationships, visual columns, suppression and rule execution are separate
//! layers; a successful raw stream does not establish PHPCS token parity.
pub mod phpcs;
use mago_database::file::FileId;
use mago_syntax::{error::SyntaxError, lexer::Lexer, settings::LexerSettings};
use mago_syntax_core::input::Input;
use std::{collections::TryReserveError, ops::Range};

/// Typed raw lexer categories, before PHPCS-specific splitting and reclassification.
pub use mago_syntax::token::TokenKind as RawKind;

/// A raw token referring to a half-open byte range in its stream's original source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token {
    /// Raw Mago category; this is not a PHPCS token code or diagnostic identifier.
    pub kind: RawKind,
    /// Zero-based original byte offsets; end is exclusive, not a visual column.
    pub span: Range<usize>,
}

/// Immutable original bytes and a validated contiguous raw token stream.
///
/// Construction is atomic: errors expose no partial token vector. Borrowing the
/// source prevents its mutation while the stream remains in use. Debug output
/// reports the byte count and token ranges without displaying source contents.
pub struct TokenStream<'source> {
    source: &'source [u8],
    tokens: Vec<Token>,
}
impl std::fmt::Debug for TokenStream<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokenStream")
            .field("source_bytes", &self.source.len())
            .field("tokens", &self.tokens)
            .finish()
    }
}
impl<'source> TokenStream<'source> {
    /// Return the unchanged input, including BOM, line endings and invalid UTF-8.
    pub fn source(&self) -> &'source [u8] {
        self.source
    }

    /// Return tokens in source order, with no whitespace or comments omitted.
    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// Borrow a token's original bytes, or return None for an out-of-range index.
    pub fn content(&self, index: usize) -> Option<&'source [u8]> {
        self.source.get(self.tokens.get(index)?.span.clone())
    }
}

/// A raw lexer, source-size, coverage, progress or allocation failure.
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The backend's 32-bit byte positions cannot represent this input length.
    SourceTooLarge { bytes: usize },
    /// The lexer rejected source at a zero-based original byte offset.
    Syntax { byte: usize, source: SyntaxError },
    /// A backend token omitted, overlapped or changed original bytes.
    Coverage { byte: usize },
    /// A defensive bound on returned tokens was reached without completing input.
    ProgressLimit,
    /// Allocating the output vector failed; no partial stream is returned.
    Allocation(TryReserveError),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceTooLarge { bytes } => {
                write!(f, "source length {bytes} exceeds 32-bit byte positions")
            }
            Self::Syntax { byte, source } => {
                write!(f, "raw PHP lexing failed at byte {byte}: ")?;
                match source {
                    SyntaxError::UnexpectedToken(_, value, _) => {
                        write!(f, "unexpected byte 0x{value:02x}")
                    }
                    SyntaxError::UnrecognizedToken(_, value, _) => {
                        write!(f, "unrecognized byte 0x{value:02x}")
                    }
                    SyntaxError::UnexpectedEndOfFile(_, _) => {
                        f.write_str("unexpected end of input")
                    }
                }
            }
            Self::Coverage { byte } => write!(f, "raw token coverage failed at byte {byte}"),
            Self::ProgressLimit => f.write_str("raw lexer token progress limit exceeded"),
            Self::Allocation(error) => write!(f, "cannot allocate raw tokens: {error}"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Syntax { source, .. } => Some(source),
            Self::Allocation(source) => Some(source),
            _ => None,
        }
    }
}

/// Lex native PHP bytes without executing source or reading files, PHP or runtime INI.
///
/// Short open tags are disabled, matching the pinned oracle's current setting;
/// standard `<?php` and `<?=` tags remain recognized. Returned kinds and boundaries
/// are raw lexer output, not PHPCS's adapted tokens or scope/position metadata.
/// Every returned byte range is checked against the same borrowed source, and
/// concatenating content in token order reconstructs that source exactly.
///
/// ```
/// let input = b"<?php echo 1;\n";
/// let stream = comb_tokenizer::lex(input)?;
/// assert_eq!(stream.source(), input);
/// assert_eq!(stream.content(0), Some(b"<?php".as_slice()));
/// assert_eq!(stream.content(usize::MAX), None);
/// # Ok::<(), comb_tokenizer::Error>(())
/// ```
///
/// # Errors
///
/// Rejects inputs longer than u32::MAX bytes, backend lexical errors, incomplete
/// or noncontiguous byte coverage, output allocation failures and more than
/// `4 * source.len() + 128` returned tokens. Failures return no partial stream.
/// The raw layer does not implement PHPCS's separate scope-nesting limit.
pub fn lex(source: &[u8]) -> Result<TokenStream<'_>, Error> {
    if source.len() > u32::MAX as usize {
        return Err(Error::SourceTooLarge {
            bytes: source.len(),
        });
    }
    let mut lexer = Lexer::new(
        Input::new(FileId::zero(), source),
        LexerSettings {
            enable_short_tags: false,
        },
    );
    let mut tokens = Vec::new();
    let mut cursor = 0usize;
    let limit = source.len().saturating_mul(4).saturating_add(128);
    while let Some(item) = lexer.advance() {
        if tokens.len() >= limit {
            return Err(Error::ProgressLimit);
        }
        let token = item.map_err(|source| {
            let byte = match &source {
                SyntaxError::UnexpectedToken(_, _, position)
                | SyntaxError::UnrecognizedToken(_, _, position)
                | SyntaxError::UnexpectedEndOfFile(_, position) => position.offset as usize,
            };
            Error::Syntax { byte, source }
        })?;
        let start = token.start.offset as usize;
        let end = start
            .checked_add(token.value.len())
            .ok_or(Error::Coverage { byte: cursor })?;
        if start != cursor || source.get(start..end) != Some(token.value) {
            return Err(Error::Coverage { byte: cursor });
        }
        tokens.try_reserve(1).map_err(Error::Allocation)?;
        tokens.push(Token {
            kind: token.kind,
            span: start..end,
        });
        cursor = end;
    }
    if cursor != source.len() {
        return Err(Error::Coverage { byte: cursor });
    }
    Ok(TokenStream { source, tokens })
}
