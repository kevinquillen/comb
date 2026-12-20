//! Explicitly limited PHPCS adaptation for flat source without mapping contexts.
mod comment;
pub mod mapped;
use std::{borrow::Cow, ops::Range};

/// A pinned PHP integer token code or PHPCS's string-valued custom code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// Built-in PHP 8.5.12 token code.
    Native(u16),
    /// PHPCS 4.0.4 token code, including the PHPCS_T_ prefix.
    Custom(&'static str),
}

/// PHPCS indexes joining the tokens of one closed docblock.
///
/// These fields already exist in lexical output, before positional and scope maps.
#[derive(Debug)]
pub struct Comment {
    /// Index of the opening marker in the complete token stream.
    pub opener: usize,
    /// Index of the closing marker in the complete token stream.
    pub closer: usize,
    /// Ordered tag indexes, present only on the opening marker, including empty lists.
    pub tags: Option<Vec<usize>>,
}

/// A source token with PHPCS identity and scalar positions, before general maps.
#[derive(Debug)]
pub struct Token<'source> {
    /// PHPCS symbolic token name.
    pub name: &'static str,
    /// Exact integer or string code from the pinned environment.
    pub code: Code,
    /// Half-open original source byte range.
    pub span: Range<usize>,
    /// Display content, possibly with tabs replaced by spaces.
    pub content: Cow<'source, [u8]>,
    /// Original bytes when tab replacement occurred, including unchanged tabs.
    pub orig_content: Option<&'source [u8]>,
    /// One-based source line.
    pub line: usize,
    /// One-based visual column using UTF-8 lengths, with byte fallback on invalid text.
    pub column: usize,
    /// PHPCS display length, excluding the configured line ending.
    pub length: usize,
    /// Whether PHP's code key precedes its type key in lexical output.
    pub code_first: bool,
    /// Whether content precedes code/type, as on comments and some nullable markers.
    pub content_first: bool,
    /// Lexical docblock relationships; docblock fields begin with content/code/type.
    pub comment: Option<Comment>,
}

/// An unsupported adaptation context or a raw lexer failure.
#[derive(Debug)]
pub enum Error {
    /// Raw source could not be tokenized losslessly.
    Raw(crate::Error),
    /// The current adapter does not support this token or context at this byte.
    Unsupported { byte: usize },
    /// EOL must be LF, CRLF or CR and tab width must be at most 16.
    Settings,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Raw(error) => write!(f, "{error}"),
            Self::Unsupported { byte } => write!(
                f,
                "PHPCS token adaptation is not implemented at byte {byte}"
            ),
            Self::Settings => f.write_str("unsupported flat tokenizer EOL or tab width"),
        }
    }
}
impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Raw(error) => Some(error),
            _ => None,
        }
    }
}

/// Adapt flat PHP source; unsupported contexts fail without returning partial tokens.
///
/// Supports inline text, PHP open/close tags, whitespace, ordinary comments,
/// variables, non-interpolated strings, numbers, echo, assignment and semicolons.
/// Blocks, brackets, calls, declarations, annotations, docblocks, interpolation,
/// binary strings remain explicitly unsupported. This is not a
/// general PHP tokenizer or PHPCS mapping implementation. Encoding is UTF-8 with
/// the pinned token-local byte fallback. EOL is explicit; tab width zero retains
/// tabs and widths 1 through 16 expand to visual stops.
///
/// ```
/// use comb_tokenizer::phpcs::{self, Code};
/// let tokens = phpcs::tokenize(b"<?php echo 1;\n", b"\n", 0)?;
/// assert_eq!(tokens[0].code, Code::Native(394));
/// assert_eq!(tokens[2].name, "T_ECHO");
/// assert_eq!(tokens[2].column, 7);
/// # Ok::<(), phpcs::Error>(())
/// ```
///
/// # Errors
/// Returns errors for raw lexing, unsupported contexts or unsupported settings.
/// No scope/parenthesis/attribute maps or auxiliary tokenizer state are returned.
pub fn tokenize<'source>(
    source: &'source [u8],
    eol: &[u8],
    tab_width: usize,
) -> Result<Vec<Token<'source>>, Error> {
    tokenize_inner(source, eol, tab_width, false)
}

/// Share byte splitting and position handling while keeping mapping admission explicit.
/// Identifier key order follows PHP.php's contextual T_STRING preservation and
/// standardiseToken branches; import markers retain their original native order.
fn tokenize_inner<'source>(
    source: &'source [u8],
    eol: &[u8],
    tab_width: usize,
    mapping: bool,
) -> Result<Vec<Token<'source>>, Error> {
    use crate::RawKind;
    if !matches!(eol, b"\n" | b"\r\n" | b"\r") || tab_width > 16 {
        return Err(Error::Settings);
    }
    let raw = crate::lex(source).map_err(Error::Raw)?;
    let mut tokens = Vec::new();
    let mut cursor = 0;
    let mut previous = "";
    let mut docblock_budget = 100_000;
    for (index, token) in raw.tokens().iter().enumerate() {
        if token.span.end <= cursor {
            continue;
        }
        let mut start = token.span.start.max(cursor);
        let mut end = token.span.end;
        let content = &source[start..end];
        if content.is_empty() {
            return Err(Error::Unsupported { byte: start });
        }
        if mapping
            && matches!(
                token.kind,
                RawKind::DocBlockComment | RawKind::MultiLineComment
            )
            && content.starts_with(b"/**")
            && content != b"/**/"
        {
            let count = comment::append(&mut tokens, source, start..end, eol, docblock_budget)?;
            docblock_budget -= count;
            cursor = end;
            continue;
        }
        if mapping
            && previous == "T_NEW"
            && !matches!(
                token.kind,
                RawKind::Whitespace
                    | RawKind::SingleLineComment
                    | RawKind::HashComment
                    | RawKind::MultiLineComment
                    | RawKind::Identifier
                    | RawKind::QualifiedIdentifier
                    | RawKind::FullyQualifiedIdentifier
                    | RawKind::Self_
                    | RawKind::Parent
                    | RawKind::Static
            )
        {
            return Err(Error::Unsupported { byte: start });
        }
        let (name, code) = match token.kind {
            RawKind::OpenTag | RawKind::ShortOpenTag => ("T_OPEN_TAG", Code::Native(394)),
            RawKind::EchoTag => ("T_OPEN_TAG_WITH_ECHO", Code::Native(395)),
            RawKind::CloseTag => {
                end += if source[end..].starts_with(b"\r\n") {
                    2
                } else if matches!(source.get(end), Some(b'\r' | b'\n')) {
                    1
                } else {
                    0
                };
                ("T_CLOSE_TAG", Code::Native(396))
            }
            RawKind::Whitespace
                if content
                    .iter()
                    .all(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')) =>
            {
                ("T_WHITESPACE", Code::Native(397))
            }
            RawKind::InlineText => ("T_INLINE_HTML", Code::Native(267)),
            RawKind::Echo => ("T_ECHO", Code::Native(291)),
            RawKind::Variable => ("T_VARIABLE", Code::Native(266)),
            RawKind::LiteralInteger => ("T_LNUMBER", Code::Native(260)),
            RawKind::LiteralFloat => ("T_DNUMBER", Code::Native(261)),
            RawKind::LiteralString if matches!(content.first(), Some(b'\'' | b'"')) => {
                ("T_CONSTANT_ENCAPSED_STRING", Code::Native(269))
            }
            RawKind::SingleLineComment | RawKind::HashComment | RawKind::MultiLineComment
                if (!content.starts_with(b"/**") || (mapping && content == b"/**/"))
                    && !content
                        .windows(6)
                        .any(|b| b.eq_ignore_ascii_case(b"phpcs:")) =>
            {
                if matches!(
                    token.kind,
                    RawKind::SingleLineComment | RawKind::HashComment
                ) {
                    end += if source[end..].starts_with(b"\r\n")
                        || source[end..].starts_with(b"\n\r")
                    {
                        2
                    } else if source.get(end) == Some(&b'\n') {
                        1
                    } else {
                        0
                    };
                }
                ("T_COMMENT", Code::Native(392))
            }
            RawKind::Namespace if mapping => ("T_NAMESPACE", Code::Native(342)),
            RawKind::Use if mapping => ("T_USE", Code::Native(318)),
            RawKind::As if mapping && !name_context(previous) => ("T_AS", Code::Native(301)),
            RawKind::Function | RawKind::Const if mapping && previous == "T_USE" => {
                ("T_STRING", Code::Native(262))
            }
            RawKind::QualifiedIdentifier if mapping => {
                if content
                    .get(..10)
                    .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"namespace\\"))
                {
                    ("T_NAME_RELATIVE", Code::Native(264))
                } else {
                    ("T_NAME_QUALIFIED", Code::Native(265))
                }
            }
            RawKind::FullyQualifiedIdentifier if mapping => {
                if [
                    b"\\true".as_slice(),
                    b"\\false",
                    b"\\null",
                    b"\\exit",
                    b"\\die",
                ]
                .iter()
                .any(|keyword| content.eq_ignore_ascii_case(keyword))
                {
                    return Err(Error::Unsupported { byte: start });
                }
                ("T_NAME_FULLY_QUALIFIED", Code::Native(263))
            }
            RawKind::Array if mapping => {
                let next = raw.tokens()[index + 1..].iter().find(|token| {
                    !matches!(
                        token.kind,
                        RawKind::Whitespace
                            | RawKind::SingleLineComment
                            | RawKind::HashComment
                            | RawKind::MultiLineComment
                            | RawKind::DocBlockComment
                    )
                });
                if matches!(previous, "T_FUNCTION" | "T_OBJECT_OPERATOR" | "T_CONST") {
                    return Err(Error::Unsupported { byte: start });
                }
                if next.is_some_and(|token| token.kind == RawKind::LeftParenthesis) {
                    ("T_ARRAY", Code::Native(344))
                } else {
                    ("T_STRING", Code::Native(262))
                }
            }
            RawKind::IntCast
            | RawKind::IntegerCast
            | RawKind::BoolCast
            | RawKind::BooleanCast
            | RawKind::FloatCast
            | RawKind::DoubleCast
            | RawKind::RealCast
            | RawKind::UnsetCast
            | RawKind::StringCast
            | RawKind::BinaryCast
            | RawKind::ArrayCast
            | RawKind::ObjectCast
            | RawKind::VoidCast
                if mapping =>
            {
                cast_identity(token.kind, content, start)?
            }
            RawKind::Asterisk if mapping => ("T_MULTIPLY", Code::Custom("PHPCS_T_MULTIPLY")),
            RawKind::Plus if mapping => ("T_PLUS", Code::Custom("PHPCS_T_PLUS")),
            RawKind::Minus if mapping => ("T_MINUS", Code::Custom("PHPCS_T_MINUS")),
            RawKind::Slash if mapping => ("T_DIVIDE", Code::Custom("PHPCS_T_DIVIDE")),
            RawKind::Percent if mapping => ("T_MODULUS", Code::Custom("PHPCS_T_MODULUS")),
            RawKind::AsteriskAsterisk if mapping => ("T_POW", Code::Native(406)),
            RawKind::QuestionQuestion if mapping => ("T_COALESCE", Code::Native(405)),
            RawKind::ColonColon if mapping => ("T_DOUBLE_COLON", Code::Native(402)),
            RawKind::Self_ if mapping && !name_context(previous) => {
                ("T_SELF", Code::Custom("PHPCS_T_SELF"))
            }
            RawKind::Parent if mapping && !name_context(previous) => {
                ("T_PARENT", Code::Custom("PHPCS_T_PARENT"))
            }
            RawKind::If if mapping => ("T_IF", Code::Native(287)),
            RawKind::ElseIf if mapping => ("T_ELSEIF", Code::Native(288)),
            RawKind::Else if mapping => ("T_ELSE", Code::Native(289)),
            RawKind::Bang if mapping => ("T_BOOLEAN_NOT", Code::Custom("PHPCS_T_BOOLEAN_NOT")),
            RawKind::EqualEqual if mapping => ("T_IS_EQUAL", Code::Native(370)),
            RawKind::BangEqual if mapping => ("T_IS_NOT_EQUAL", Code::Native(371)),
            RawKind::EqualEqualEqual if mapping => ("T_IS_IDENTICAL", Code::Native(372)),
            RawKind::BangEqualEqual if mapping => ("T_IS_NOT_IDENTICAL", Code::Native(373)),
            RawKind::PipePipe if mapping => ("T_BOOLEAN_OR", Code::Native(368)),
            RawKind::AmpersandAmpersand if mapping => ("T_BOOLEAN_AND", Code::Native(369)),
            RawKind::LessThan if mapping => ("T_LESS_THAN", Code::Custom("PHPCS_T_LESS_THAN")),
            RawKind::GreaterThan if mapping => {
                ("T_GREATER_THAN", Code::Custom("PHPCS_T_GREATER_THAN"))
            }
            RawKind::LessThanEqual if mapping => ("T_IS_SMALLER_OR_EQUAL", Code::Native(374)),
            RawKind::GreaterThanEqual if mapping => ("T_IS_GREATER_OR_EQUAL", Code::Native(375)),
            RawKind::Colon if mapping => ("T_COLON", Code::Custom("PHPCS_T_COLON")),
            RawKind::Question if mapping => ("T_NULLABLE", Code::Custom("PHPCS_T_NULLABLE")),
            RawKind::Global if mapping && !name_context(previous) => {
                ("T_GLOBAL", Code::Native(320))
            }
            RawKind::Include if mapping && !name_context(previous) => {
                ("T_INCLUDE", Code::Native(272))
            }
            RawKind::IncludeOnce if mapping && !name_context(previous) => {
                ("T_INCLUDE_ONCE", Code::Native(273))
            }
            RawKind::Require if mapping && !name_context(previous) => {
                ("T_REQUIRE", Code::Native(275))
            }
            RawKind::RequireOnce if mapping && !name_context(previous) => {
                ("T_REQUIRE_ONCE", Code::Native(276))
            }
            RawKind::DirConstant if mapping && !name_context(previous) => {
                ("T_DIR", Code::Native(348))
            }
            RawKind::FileConstant if mapping && !name_context(previous) => {
                ("T_FILE", Code::Native(347))
            }
            RawKind::LineConstant if mapping && !name_context(previous) => {
                ("T_LINE", Code::Native(346))
            }
            RawKind::FunctionConstant if mapping && !name_context(previous) => {
                ("T_FUNC_C", Code::Native(352))
            }
            RawKind::MethodConstant if mapping && !name_context(previous) => {
                ("T_METHOD_C", Code::Native(351))
            }
            RawKind::ClassConstant if mapping && !name_context(previous) => {
                ("T_CLASS_C", Code::Native(349))
            }
            RawKind::TraitConstant if mapping && !name_context(previous) => {
                ("T_TRAIT_C", Code::Native(350))
            }
            RawKind::NamespaceConstant if mapping && !name_context(previous) => {
                ("T_NS_C", Code::Native(354))
            }
            RawKind::Dot if mapping => ("T_STRING_CONCAT", Code::Custom("PHPCS_T_STRING_CONCAT")),
            RawKind::Instanceof if mapping && !name_context(previous) => {
                ("T_INSTANCEOF", Code::Native(283))
            }
            RawKind::QuestionQuestionEqual if mapping => ("T_COALESCE_EQUAL", Code::Native(367)),
            RawKind::PlusEqual if mapping => ("T_PLUS_EQUAL", Code::Native(356)),
            RawKind::MinusEqual if mapping => ("T_MINUS_EQUAL", Code::Native(357)),
            RawKind::AsteriskEqual if mapping => ("T_MUL_EQUAL", Code::Native(358)),
            RawKind::SlashEqual if mapping => ("T_DIV_EQUAL", Code::Native(359)),
            RawKind::PercentEqual if mapping => ("T_MOD_EQUAL", Code::Native(361)),
            RawKind::AsteriskAsteriskEqual if mapping => ("T_POW_EQUAL", Code::Native(407)),
            RawKind::DotEqual if mapping => ("T_CONCAT_EQUAL", Code::Native(360)),
            RawKind::AmpersandEqual if mapping => ("T_AND_EQUAL", Code::Native(362)),
            RawKind::PipeEqual if mapping => ("T_OR_EQUAL", Code::Native(363)),
            RawKind::CaretEqual if mapping => ("T_XOR_EQUAL", Code::Native(364)),
            RawKind::LeftShiftEqual if mapping => ("T_SL_EQUAL", Code::Native(365)),
            RawKind::RightShiftEqual if mapping => ("T_SR_EQUAL", Code::Native(366)),
            RawKind::LeftShift if mapping => ("T_SL", Code::Native(377)),
            RawKind::RightShift if mapping => ("T_SR", Code::Native(378)),
            RawKind::LessThanEqualGreaterThan if mapping => ("T_SPACESHIP", Code::Native(376)),
            RawKind::PlusPlus if mapping => ("T_INC", Code::Native(379)),
            RawKind::MinusMinus if mapping => ("T_DEC", Code::Native(380)),
            RawKind::And if mapping && !name_context(previous) => {
                ("T_LOGICAL_AND", Code::Native(279))
            }
            RawKind::Or if mapping && !name_context(previous) => {
                ("T_LOGICAL_OR", Code::Native(277))
            }
            RawKind::Xor if mapping && !name_context(previous) => {
                ("T_LOGICAL_XOR", Code::Native(278))
            }
            RawKind::Ampersand if mapping => ("T_BITWISE_AND", Code::Custom("PHPCS_T_BITWISE_AND")),
            RawKind::Pipe if mapping => ("T_BITWISE_OR", Code::Custom("PHPCS_T_BITWISE_OR")),
            RawKind::Caret if mapping => ("T_BITWISE_XOR", Code::Custom("PHPCS_T_BITWISE_XOR")),
            RawKind::Tilde if mapping => ("T_BITWISE_NOT", Code::Custom("PHPCS_T_BITWISE_NOT")),
            RawKind::Foreach if mapping && !name_context(previous) => {
                ("T_FOREACH", Code::Native(297))
            }
            RawKind::Break if mapping && !name_context(previous) => ("T_BREAK", Code::Native(307)),
            RawKind::Continue if mapping && !name_context(previous) => {
                ("T_CONTINUE", Code::Native(308))
            }
            RawKind::Empty if mapping && !name_context(previous) => ("T_EMPTY", Code::Native(334)),
            RawKind::Isset if mapping && !name_context(previous) => ("T_ISSET", Code::Native(333)),
            RawKind::Unset if mapping && !name_context(previous) => ("T_UNSET", Code::Native(332)),
            RawKind::Callable if mapping && !name_context(previous) => {
                ("T_CALLABLE", Code::Native(345))
            }
            RawKind::DotDotDot if mapping => ("T_ELLIPSIS", Code::Native(404)),
            RawKind::New if mapping => ("T_NEW", Code::Native(284)),
            RawKind::Throw if mapping => ("T_THROW", Code::Native(317)),
            RawKind::Return if mapping => ("T_RETURN", Code::Native(313)),
            RawKind::Const if mapping => ("T_CONST", Code::Native(312)),
            RawKind::LeftBracket if mapping => (
                "T_OPEN_SQUARE_BRACKET",
                Code::Custom("PHPCS_T_OPEN_SQUARE_BRACKET"),
            ),
            RawKind::RightBracket if mapping => (
                "T_CLOSE_SQUARE_BRACKET",
                Code::Custom("PHPCS_T_CLOSE_SQUARE_BRACKET"),
            ),
            RawKind::EqualGreaterThan if mapping => ("T_DOUBLE_ARROW", Code::Native(391)),
            RawKind::True if mapping && !name_context(previous) => {
                ("T_TRUE", Code::Custom("PHPCS_T_TRUE"))
            }
            RawKind::False if mapping && !name_context(previous) => {
                ("T_FALSE", Code::Custom("PHPCS_T_FALSE"))
            }
            RawKind::Null if mapping && !name_context(previous) => {
                ("T_NULL", Code::Custom("PHPCS_T_NULL"))
            }
            RawKind::Class if mapping && previous == "T_DOUBLE_COLON" => {
                ("T_STRING", Code::Native(262))
            }
            RawKind::Class if mapping => ("T_CLASS", Code::Native(336)),
            RawKind::Trait if mapping => ("T_TRAIT", Code::Native(337)),
            RawKind::Extends if mapping => ("T_EXTENDS", Code::Native(340)),
            RawKind::Implements if mapping => ("T_IMPLEMENTS", Code::Native(341)),
            RawKind::Final if mapping => ("T_FINAL", Code::Native(323)),
            RawKind::Abstract if mapping => ("T_ABSTRACT", Code::Native(322)),
            RawKind::Readonly if mapping => ("T_READONLY", Code::Native(330)),
            RawKind::Static if mapping && !name_context(previous) => {
                ("T_STATIC", Code::Native(321))
            }
            RawKind::Public if mapping => ("T_PUBLIC", Code::Native(326)),
            RawKind::Protected if mapping => ("T_PROTECTED", Code::Native(325)),
            RawKind::Private if mapping => ("T_PRIVATE", Code::Native(324)),
            RawKind::Function if mapping && !name_context(previous) => {
                ("T_FUNCTION", Code::Native(310))
            }
            RawKind::Identifier if mapping => ("T_STRING", Code::Native(262)),
            RawKind::MinusGreaterThan if mapping => ("T_OBJECT_OPERATOR", Code::Native(389)),
            RawKind::LeftParenthesis if mapping => (
                "T_OPEN_PARENTHESIS",
                Code::Custom("PHPCS_T_OPEN_PARENTHESIS"),
            ),
            RawKind::RightParenthesis if mapping => (
                "T_CLOSE_PARENTHESIS",
                Code::Custom("PHPCS_T_CLOSE_PARENTHESIS"),
            ),
            RawKind::LeftBrace if mapping => (
                "T_OPEN_CURLY_BRACKET",
                Code::Custom("PHPCS_T_OPEN_CURLY_BRACKET"),
            ),
            RawKind::RightBrace if mapping => (
                "T_CLOSE_CURLY_BRACKET",
                Code::Custom("PHPCS_T_CLOSE_CURLY_BRACKET"),
            ),
            RawKind::Comma if mapping => ("T_COMMA", Code::Custom("PHPCS_T_COMMA")),
            RawKind::Equal => ("T_EQUAL", Code::Custom("PHPCS_T_EQUAL")),
            RawKind::Semicolon => ("T_SEMICOLON", Code::Custom("PHPCS_T_SEMICOLON")),
            _ => return Err(Error::Unsupported { byte: start }),
        };
        if token.kind == RawKind::Whitespace
            && index > 0
            && raw.tokens()[index - 1].kind == RawKind::OpenTag
            && (content[0] != b' ' || content.len() == 1)
        {
            let first = if content.starts_with(b"\r\n") { 2 } else { 1 };
            append(&mut tokens, source, start..start + first, name, code, true);
            start += first;
        }
        let has_eol = source[start..end].windows(eol.len()).any(|b| b == eol);
        let preserved_identifier = token.kind != RawKind::Identifier
            || matches!(
                previous,
                "T_FUNCTION"
                    | "T_OBJECT_OPERATOR"
                    | "T_NAMESPACE"
                    | "T_USE"
                    | "T_CLASS"
                    | "T_TRAIT"
                    | "T_EXTENDS"
                    | "T_IMPLEMENTS"
                    | "T_CONST"
                    | "T_DOUBLE_COLON"
                    | "T_NEW"
            )
            || raw.tokens()[index + 1..]
                .iter()
                .find(|token| {
                    !matches!(
                        token.kind,
                        RawKind::Whitespace
                            | RawKind::SingleLineComment
                            | RawKind::HashComment
                            | RawKind::MultiLineComment
                            | RawKind::DocBlockComment
                    )
                })
                .is_some_and(|token| token.kind == RawKind::LeftParenthesis);
        let content_first = name == "T_NULLABLE" && previous != "T_COLON";
        let code_first = matches!(name, "T_NULLABLE" | "T_BINARY_CAST" | "T_BITWISE_AND")
            || (!matches!(code, Code::Custom(_)) && !has_eol && preserved_identifier);
        if !matches!(name, "T_WHITESPACE" | "T_COMMENT") {
            previous = name;
        }
        while start < end {
            let next = source[start..end]
                .windows(eol.len())
                .position(|b| b == eol)
                .map_or(end, |offset| start + offset + eol.len());
            append(&mut tokens, source, start..next, name, code, code_first);
            if let Some(token) = tokens.last_mut() {
                token.content_first = content_first;
            }
            start = next;
        }
        cursor = end;
    }
    let mut line = 1;
    let mut column = 1;
    for token in &mut tokens {
        token.line = line;
        token.column = column;
        let original = token.content.as_ref();
        let width = if matches!(
            token.name,
            "T_WHITESPACE"
                | "T_COMMENT"
                | "T_DOC_COMMENT_WHITESPACE"
                | "T_DOC_COMMENT_STRING"
                | "T_CONSTANT_ENCAPSED_STRING"
                | "T_INLINE_HTML"
        ) {
            tab_width
        } else {
            0
        };
        let (content, length) = expand_tabs(original, column, width);
        if let Some(content) = content {
            token.orig_content = Some(&source[token.span.clone()]);
            token.content = Cow::Owned(content);
        }
        token.length = length;
        column += length;
        if token.content.windows(eol.len()).any(|b| b == eol) {
            token.length -= eol.len();
            line += 1;
            column = 1;
        }
    }
    Ok(tokens)
}

/// Append original bytes before position and display-content transformation.
fn append<'source>(
    tokens: &mut Vec<Token<'source>>,
    source: &'source [u8],
    span: Range<usize>,
    name: &'static str,
    code: Code,
    code_first: bool,
) {
    tokens.push(Token {
        name,
        code,
        content: Cow::Borrowed(&source[span.clone()]),
        span,
        orig_content: None,
        line: 0,
        column: 0,
        length: 0,
        code_first,
        content_first: name.starts_with("T_DOC_COMMENT_"),
        comment: None,
    });
}

/// Match iconv's token-local UTF-8 length, falling back to bytes on invalid text.
fn length(content: &[u8]) -> usize {
    std::str::from_utf8(content).map_or(content.len(), |s| s.chars().count())
}

/// Expand tab stops using a separate UTF-8 fallback for each intervening segment.
fn expand_tabs(content: &[u8], column: usize, width: usize) -> (Option<Vec<u8>>, usize) {
    if width == 0 || !content.contains(&b'\t') {
        return (None, length(content));
    }
    let mut result = Vec::new();
    let mut total = 0;
    for (index, segment) in content.split(|b| *b == b'\t').enumerate() {
        if index > 0 {
            let padding = width - ((column - 1 + total) % width);
            result.resize(result.len() + padding, b' ');
            total += padding;
        }
        result.extend_from_slice(segment);
        total += length(segment);
    }
    (Some(result), total)
}

/// Match pinned PHP cast spellings, whose whitespace is narrower than Mago's.
/// Casts have no parenthesis-map entries. Legacy real/unset casts retain their tokens;
/// embedded whitespace or line breaks return the original byte-positioned error.
fn cast_identity(
    kind: crate::RawKind,
    content: &[u8],
    byte: usize,
) -> Result<(&'static str, Code), Error> {
    use crate::RawKind;
    let (spelling, name, code): (&[u8], _, _) = match kind {
        RawKind::IntCast => (b"int", "T_INT_CAST", Code::Native(381)),
        RawKind::IntegerCast => (b"integer", "T_INT_CAST", Code::Native(381)),
        RawKind::BoolCast => (b"bool", "T_BOOL_CAST", Code::Native(386)),
        RawKind::BooleanCast => (b"boolean", "T_BOOL_CAST", Code::Native(386)),
        RawKind::FloatCast => (b"float", "T_DOUBLE_CAST", Code::Native(382)),
        RawKind::RealCast => (b"real", "T_DOUBLE_CAST", Code::Native(382)),
        RawKind::UnsetCast => (b"unset", "T_UNSET_CAST", Code::Native(387)),
        RawKind::DoubleCast => (b"double", "T_DOUBLE_CAST", Code::Native(382)),
        RawKind::StringCast => (b"string", "T_STRING_CAST", Code::Native(383)),
        RawKind::BinaryCast => (
            b"binary",
            "T_BINARY_CAST",
            Code::Custom("PHPCS_T_BINARY_CAST"),
        ),
        RawKind::ArrayCast => (b"array", "T_ARRAY_CAST", Code::Native(384)),
        RawKind::ObjectCast => (b"object", "T_OBJECT_CAST", Code::Native(385)),
        RawKind::VoidCast => (b"void", "T_VOID_CAST", Code::Native(388)),
        _ => return Err(Error::Unsupported { byte }),
    };
    let inner = content
        .strip_prefix(b"(")
        .and_then(|c| c.strip_suffix(b")"));
    if content
        .iter()
        .any(|b| b.is_ascii_whitespace() && !matches!(b, b' ' | b'\t'))
        || !inner.is_some_and(|c| c.trim_ascii().eq_ignore_ascii_case(spelling))
    {
        return Err(Error::Unsupported { byte });
    }
    Ok((name, code))
}

/// Keep admitted keywords out of unported contextual name positions.
fn name_context(previous: &str) -> bool {
    matches!(
        previous,
        "T_FUNCTION"
            | "T_OBJECT_OPERATOR"
            | "T_NAMESPACE"
            | "T_USE"
            | "T_CLASS"
            | "T_TRAIT"
            | "T_EXTENDS"
            | "T_IMPLEMENTS"
            | "T_AS"
            | "T_DOUBLE_COLON"
    )
}
