//! Bounded namespace/import and function/call token maps over the shared PHPCS byte adaptation.
//!
//! Translates the supported branches of PHPCS 4.0.4 Tokenizer.php's token,
//! parenthesis-nesting, scope and level maps. The original Squiz/PHPCSStandards
//! copyright and BSD-3-Clause terms are retained in THIRD_PARTY_NOTICES.md and
//! compatibility/oracle/PHPCS-LICENSE.txt.
use super::{Code, Error, Token};

/// One optional PHPCS relationship field, retained in assignment order.
/// Parenthesis closers distinguish a present null from an absent field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Relationship {
    /// Token index of the opening parenthesis.
    ParenthesisOpener(usize),
    /// Token index of the closer, or an explicitly present null.
    ParenthesisCloser(Option<usize>),
    /// Token index owning the pair, such as a function declaration.
    ParenthesisOwner(usize),
    /// Ordered surrounding opening/closing parenthesis index pairs.
    NestedParenthesis(Vec<(usize, usize)>),
    /// Token index of the opening curly bracket.
    BracketOpener(usize),
    /// Token index of the closing curly bracket.
    BracketCloser(usize),
    /// Token index of the scope's declaring function.
    ScopeCondition(usize),
    /// Token index of the scope's opening curly bracket.
    ScopeOpener(usize),
    /// Token index of the scope's closing curly bracket.
    ScopeCloser(usize),
}
impl Relationship {
    /// Return the exact upstream field name, independently of its value.
    pub fn name(&self) -> &'static str {
        match self {
            Self::ParenthesisOpener(_) => "parenthesis_opener",
            Self::ParenthesisCloser(_) => "parenthesis_closer",
            Self::ParenthesisOwner(_) => "parenthesis_owner",
            Self::NestedParenthesis(_) => "nested_parenthesis",
            Self::BracketOpener(_) => "bracket_opener",
            Self::BracketCloser(_) => "bracket_closer",
            Self::ScopeCondition(_) => "scope_condition",
            Self::ScopeOpener(_) => "scope_opener",
            Self::ScopeCloser(_) => "scope_closer",
        }
    }
}

/// A positioned token with ordered mapping fields and its containing scope stack.
/// The scalar token retains original-byte spans and display content separately.
#[derive(Debug)]
pub struct MappedToken<'source> {
    /// Shared lexical identity, bytes and scalar positions.
    pub scalar: Token<'source>,
    /// Additional fields in upstream assignment order, before level/conditions.
    pub relationships: Vec<Relationship>,
    /// Number of active scopes at this token, excluding its own opening/closing boundary.
    pub level: usize,
    /// Ordered enclosing scope owner indexes and their exact token codes.
    pub conditions: Vec<(usize, Code)>,
}

/// Adapt supported flat source and bounded named-function/call mapping contexts.
///
/// This entry point preserves relationship field presence and order. The older
/// flat adapter continues to reject mapping contexts. Supports named functions
/// with empty parameter lists, their curly scopes and simple nested calls/method
/// calls, unbracketed namespaces, ungrouped imports and qualified names.
/// Closed docblocks retain lexical splits and comment indexes, including inside maps.
/// Bracketed namespaces, grouped imports, trait/closure uses and other scope kinds,
/// parameters, return types, anonymous functions,
/// incomplete delimiter pairs and PHP/HTML transitions inside scopes fail closed.
/// General PHP syntax and auxiliary tokenizer state remain unsupported.
/// No PHP or source execution occurs.
///
/// ```
/// use comb_tokenizer::phpcs::mapped::{self, Relationship};
/// let tokens = mapped::tokenize(b"<?php function f() { f(); }", b"\n", 0)?;
/// assert!(tokens.iter().any(|token| token.relationships.iter()
///     .any(|field| matches!(field, Relationship::ScopeCondition(_)))));
/// # Ok::<(), comb_tokenizer::phpcs::Error>(())
/// ```
///
/// # Errors
/// Returns positioned unsupported-context errors or raw lexical/settings failures.
/// Active parenthesis and curly stacks admit 64 entries each. Nested-parenthesis
/// and condition snapshots share a 100,000-entry bound; exceeding either bound
/// returns a positioned unsupported-context error. Docblock expansion admits at most
/// 100,000 pieces across the input. Unclosed comments and PHPCS instructions fail
/// explicitly. No partial stream escapes.
pub fn tokenize<'source>(
    source: &'source [u8],
    eol: &[u8],
    width: usize,
) -> Result<Vec<MappedToken<'source>>, Error> {
    use Relationship::*;
    let mut tokens = super::tokenize_inner(source, eol, width, true)?
        .into_iter()
        .map(|scalar| MappedToken {
            scalar,
            relationships: vec![],
            level: 0,
            conditions: vec![],
        })
        .collect::<Vec<_>>();
    declarations(&tokens)?;
    let mut owners = vec![None; tokens.len()];
    for i in 0..tokens.len() {
        if tokens[i].scalar.name != "T_FUNCTION" {
            continue;
        }
        let name = next(&tokens, i + 1).ok_or_else(|| unsupported(&tokens[i]))?;
        if tokens[name].scalar.name != "T_STRING" {
            return Err(unsupported(&tokens[i]));
        }
        let open = next(&tokens, name + 1).ok_or_else(|| unsupported(&tokens[i]))?;
        if tokens[open].scalar.name != "T_OPEN_PARENTHESIS" {
            return Err(unsupported(&tokens[i]));
        }
        owners[open] = Some(i);
        put(&mut tokens[i], ParenthesisOpener(open));
        put(&mut tokens[i], ParenthesisCloser(None));
        put(&mut tokens[i], ParenthesisOwner(i));
        put(&mut tokens[open], ParenthesisOpener(open));
        put(&mut tokens[open], ParenthesisOwner(i));
    }
    let mut parentheses = Vec::new();
    let mut braces = Vec::new();
    for i in 0..tokens.len() {
        match tokens[i].scalar.name {
            "T_OPEN_PARENTHESIS" => {
                if parentheses.len() >= 64 {
                    return Err(unsupported(&tokens[i]));
                }
                parentheses.push(i);
                put(&mut tokens[i], ParenthesisOpener(i));
            }
            "T_CLOSE_PARENTHESIS" => {
                let open = parentheses.pop().ok_or_else(|| unsupported(&tokens[i]))?;
                if let Some(owner) = owners[open] {
                    put(&mut tokens[owner], ParenthesisCloser(Some(i)));
                    put(&mut tokens[i], ParenthesisOwner(owner));
                }
                put(&mut tokens[i], ParenthesisOpener(open));
                put(&mut tokens[i], ParenthesisCloser(Some(i)));
                put(&mut tokens[open], ParenthesisCloser(Some(i)));
            }
            "T_OPEN_CURLY_BRACKET" => {
                if braces.len() >= 64 {
                    return Err(unsupported(&tokens[i]));
                }
                braces.push(i);
            }
            "T_CLOSE_CURLY_BRACKET" => {
                let open = braces.pop().ok_or_else(|| unsupported(&tokens[i]))?;
                put(&mut tokens[i], BracketOpener(open));
                put(&mut tokens[i], BracketCloser(i));
                put(&mut tokens[open], BracketOpener(open));
                put(&mut tokens[open], BracketCloser(i));
            }
            _ => (),
        }
    }
    if let Some(&open) = parentheses.first().or(braces.first()) {
        return Err(unsupported(&tokens[open]));
    }
    let mut nesting = Vec::new();
    let mut entries = 0usize;
    for (i, token) in tokens.iter_mut().enumerate() {
        let open = token
            .relationships
            .iter()
            .any(|r| matches!(r, ParenthesisOpener(n) if *n == i));
        let close = token
            .relationships
            .iter()
            .any(|r| matches!(r, ParenthesisCloser(Some(n)) if *n == i));
        if close {
            nesting.pop();
        }
        if !nesting.is_empty() {
            entries += nesting.len();
            if entries > 100_000 {
                return Err(unsupported(token));
            }
            put(token, NestedParenthesis(nesting.clone()));
        }
        if open {
            nesting.push((i, closer(token)?));
        }
    }
    let mut scope_start = vec![None; tokens.len()];
    let mut scope_end = vec![None; tokens.len()];
    for i in 0..tokens.len() {
        if tokens[i].scalar.name != "T_FUNCTION" {
            continue;
        }
        let open = tokens[i]
            .relationships
            .iter()
            .find_map(|r| match r {
                ParenthesisOpener(n) => Some(*n),
                _ => None,
            })
            .ok_or_else(|| unsupported(&tokens[i]))?;
        let close = closer(&tokens[i])?;
        if next(&tokens, open + 1) != Some(close) {
            return Err(unsupported(&tokens[i]));
        }
        let body = next(&tokens, close + 1).ok_or_else(|| unsupported(&tokens[i]))?;
        if tokens[body].scalar.name != "T_OPEN_CURLY_BRACKET" {
            return Err(unsupported(&tokens[body]));
        }
        let end = tokens[body]
            .relationships
            .iter()
            .find_map(|r| match r {
                BracketCloser(n) => Some(*n),
                _ => None,
            })
            .ok_or_else(|| unsupported(&tokens[body]))?;
        scope_start[body] = Some(i);
        scope_end[end] = Some(i);
        for index in [i, body, end] {
            put(&mut tokens[index], ScopeCondition(i));
            put(&mut tokens[index], ScopeOpener(body));
            put(&mut tokens[index], ScopeCloser(end));
        }
    }
    let mut conditions = Vec::new();
    for (i, token) in tokens.iter_mut().enumerate() {
        if matches!(
            token.scalar.name,
            "T_OPEN_CURLY_BRACKET" | "T_CLOSE_CURLY_BRACKET"
        ) && scope_start[i].is_none()
            && scope_end[i].is_none()
        {
            return Err(unsupported(token));
        }
        if let Some(owner) = scope_end[i]
            && conditions.pop() != Some((owner, Code::Native(310)))
        {
            return Err(unsupported(token));
        }
        if !conditions.is_empty() && matches!(token.scalar.name, "T_CLOSE_TAG" | "T_INLINE_HTML") {
            return Err(unsupported(token));
        }
        entries += conditions.len();
        if entries > 100_000 {
            return Err(unsupported(token));
        }
        token.level = conditions.len();
        token.conditions = conditions.clone();
        if let Some(owner) = scope_start[i] {
            conditions.push((owner, Code::Native(310)));
        }
    }
    Ok(tokens)
}

/// Replace a previously assigned field in place, preserving PHP insertion order.
fn put(token: &mut MappedToken<'_>, value: Relationship) {
    if let Some(old) = token
        .relationships
        .iter_mut()
        .find(|old| old.name() == value.name())
    {
        *old = value;
    } else {
        token.relationships.push(value);
    }
}

/// Skip the supported subset of upstream EMPTY_TOKENS without inspecting source text.
fn next(tokens: &[MappedToken<'_>], start: usize) -> Option<usize> {
    (start..tokens.len()).find(|i| {
        !matches!(tokens[*i].scalar.name, "T_WHITESPACE" | "T_COMMENT")
            && tokens[*i].scalar.comment.is_none()
    })
}

/// Retrieve a completed parenthesis pair; absent and null values stay distinct in storage.
fn closer(token: &MappedToken<'_>) -> Result<usize, Error> {
    token
        .relationships
        .iter()
        .find_map(|r| match r {
            Relationship::ParenthesisCloser(n) => *n,
            _ => None,
        })
        .ok_or_else(|| unsupported(token))
}

/// Report the source byte where the bounded mapping contract was exceeded.
fn unsupported(token: &MappedToken<'_>) -> Error {
    Error::Unsupported {
        byte: token.scalar.span.start,
    }
}

/// Admit only unbracketed top-level namespace declarations and ungrouped imports.
/// This guard prevents trait/closure uses and unported namespace/group scope maps
/// from acquiring plausible but incomplete metadata. It is not a PHP parser.
fn declarations(tokens: &[MappedToken<'_>]) -> Result<(), Error> {
    let mut depth = 0usize;
    let mut parentheses = 0usize;
    for (i, token) in tokens.iter().enumerate() {
        let kind = token.scalar.name;
        if kind == "T_OPEN_PARENTHESIS" {
            parentheses += 1;
        }
        if kind == "T_CLOSE_PARENTHESIS" {
            parentheses = parentheses.saturating_sub(1);
        }
        if kind == "T_OPEN_CURLY_BRACKET" {
            depth += 1;
        }
        if kind == "T_CLOSE_CURLY_BRACKET" {
            depth = depth.saturating_sub(1);
        }
        if !matches!(kind, "T_NAMESPACE" | "T_USE") {
            continue;
        }
        if depth != 0 || parentheses != 0 {
            return Err(unsupported(token));
        }
        let mut cursor = next(tokens, i + 1).ok_or_else(|| unsupported(token))?;
        if kind == "T_NAMESPACE" {
            if !matches!(tokens[cursor].scalar.name, "T_STRING" | "T_NAME_QUALIFIED") {
                return Err(unsupported(&tokens[cursor]));
            }
            cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(token))?;
            if tokens[cursor].scalar.name != "T_SEMICOLON" {
                return Err(unsupported(&tokens[cursor]));
            }
            continue;
        }
        if tokens[cursor].scalar.name == "T_STRING"
            && [b"function".as_slice(), b"const"]
                .iter()
                .any(|keyword| tokens[cursor].scalar.content.eq_ignore_ascii_case(keyword))
        {
            cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(token))?;
        }
        loop {
            if !matches!(
                tokens[cursor].scalar.name,
                "T_STRING" | "T_NAME_QUALIFIED" | "T_NAME_FULLY_QUALIFIED"
            ) {
                return Err(unsupported(&tokens[cursor]));
            }
            cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(token))?;
            if tokens[cursor].scalar.name == "T_AS" {
                cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(token))?;
                if tokens[cursor].scalar.name != "T_STRING" {
                    return Err(unsupported(&tokens[cursor]));
                }
                cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(token))?;
            }
            match tokens[cursor].scalar.name {
                "T_SEMICOLON" => break,
                "T_COMMA" => cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(token))?,
                _ => return Err(unsupported(&tokens[cursor])),
            }
        }
    }
    Ok(())
}
