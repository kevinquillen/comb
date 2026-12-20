//! Bounded PHPCS namespace/import, class/trait and function/call token maps over the shared PHPCS byte adaptation.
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
    /// Token index of the opening curly or square bracket.
    BracketOpener(usize),
    /// Token index of the closing curly or square bracket.
    BracketCloser(usize),
    /// Token index of the scope's declaring function, class or trait.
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
    /// Adapted identity, original-byte spans and mapped scalar positions.
    pub scalar: Token<'source>,
    /// Original lexical identity when the mapped PHPCS pass retokenizes this token.
    /// None means lexical and mapped names/codes are identical; bytes and order stay exact.
    pub lexical_identity: Option<(&'static str, Code)>,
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
/// Named class/trait declarations support inheritance headers and simple methods
/// with empty parameter lists, including verified class/method modifiers.
/// Long/short array expressions and dereferencing retain distinct lexical/mapped
/// identities and exact square/parenthesis relationships. Destructuring, unpacking,
/// references, array type contexts and unported expressions fail explicitly.
/// Properties, trait composition, anonymous classes and general signatures fail closed.
/// Mago performs raw lexing; these maps adapt its tokens to the PHPCS contract.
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
/// Active parenthesis, curly and square stacks admit 64 entries each. Nested-parenthesis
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
            lexical_identity: None,
            relationships: vec![],
            level: 0,
            conditions: vec![],
        })
        .collect::<Vec<_>>();
    declarations(&tokens)?;
    let mut owners = vec![None; tokens.len()];
    for i in 0..tokens.len() {
        let open = match tokens[i].scalar.name {
            "T_FUNCTION" => {
                let name = next(&tokens, i + 1).ok_or_else(|| unsupported(&tokens[i]))?;
                if tokens[name].scalar.name != "T_STRING" {
                    return Err(unsupported(&tokens[i]));
                }
                next(&tokens, name + 1).ok_or_else(|| unsupported(&tokens[i]))?
            }
            "T_ARRAY" => next(&tokens, i + 1).ok_or_else(|| unsupported(&tokens[i]))?,
            _ => continue,
        };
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
    let mut squares = Vec::new();
    let mut delimiters = Vec::new();
    for i in 0..tokens.len() {
        let name = tokens[i].scalar.name;
        match name {
            "T_OPEN_PARENTHESIS" | "T_OPEN_CURLY_BRACKET" | "T_OPEN_SQUARE_BRACKET" => {
                delimiters.push(name)
            }
            "T_CLOSE_PARENTHESIS" | "T_CLOSE_CURLY_BRACKET" | "T_CLOSE_SQUARE_BRACKET" => {
                let expected = match name {
                    "T_CLOSE_PARENTHESIS" => "T_OPEN_PARENTHESIS",
                    "T_CLOSE_CURLY_BRACKET" => "T_OPEN_CURLY_BRACKET",
                    _ => "T_OPEN_SQUARE_BRACKET",
                };
                if delimiters.pop() != Some(expected) {
                    return Err(unsupported(&tokens[i]));
                }
            }
            _ => (),
        }
        match name {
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
            "T_OPEN_SQUARE_BRACKET" => {
                if squares.len() >= 64 {
                    return Err(unsupported(&tokens[i]));
                }
                squares.push(i);
            }
            "T_CLOSE_SQUARE_BRACKET" => {
                let open = squares.pop().ok_or_else(|| unsupported(&tokens[i]))?;
                put(&mut tokens[i], BracketOpener(open));
                put(&mut tokens[i], BracketCloser(i));
                put(&mut tokens[open], BracketOpener(open));
                put(&mut tokens[open], BracketCloser(i));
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
    if let Some(&open) = parentheses.first().or(braces.first()).or(squares.first()) {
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
        let body = match tokens[i].scalar.name {
            "T_FUNCTION" => {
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
                next(&tokens, close + 1).ok_or_else(|| unsupported(&tokens[i]))?
            }
            "T_CLASS" | "T_TRAIT" => class_body(&tokens, i)?,
            _ => continue,
        };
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
    let codes = tokens
        .iter()
        .map(|token| token.scalar.code)
        .collect::<Vec<_>>();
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
            && conditions.pop() != Some((owner, codes[owner]))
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
            conditions.push((owner, codes[owner]));
        }
    }
    class_members(&tokens)?;
    arrays(&mut tokens)?;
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

/// Locate a named class/trait body within the admitted inheritance-header grammar.
/// Namespace-relative bases retain one T_NAME_RELATIVE token rather than starting
/// a namespace scope, matching the pinned upstream namespace-operator regression.
fn class_body(tokens: &[MappedToken<'_>], owner: usize) -> Result<usize, Error> {
    let step = |i| next(tokens, i).ok_or_else(|| unsupported(&tokens[owner]));
    let name = step(owner + 1)?;
    if tokens[name].scalar.name != "T_STRING" {
        return Err(unsupported(&tokens[name]));
    }
    let mut cursor = step(name + 1)?;
    if tokens[owner].scalar.name == "T_CLASS" {
        if tokens[cursor].scalar.name == "T_EXTENDS" {
            cursor = step(cursor + 1)?;
            if !class_name(&tokens[cursor]) {
                return Err(unsupported(&tokens[cursor]));
            }
            cursor = step(cursor + 1)?;
        }
        if tokens[cursor].scalar.name == "T_IMPLEMENTS" {
            loop {
                cursor = step(cursor + 1)?;
                if !class_name(&tokens[cursor]) {
                    return Err(unsupported(&tokens[cursor]));
                }
                cursor = step(cursor + 1)?;
                if tokens[cursor].scalar.name != "T_COMMA" {
                    break;
                }
            }
        }
    }
    if tokens[cursor].scalar.name != "T_OPEN_CURLY_BRACKET" {
        return Err(unsupported(&tokens[cursor]));
    }
    Ok(cursor)
}

/// Recognize an ordinary or qualified parent/interface name without inventing scopes.
fn class_name(token: &MappedToken<'_>) -> bool {
    matches!(
        token.scalar.name,
        "T_STRING" | "T_NAME_QUALIFIED" | "T_NAME_FULLY_QUALIFIED" | "T_NAME_RELATIVE"
    )
}

/// Retrieve a completed scope boundary after the mapping pass has established it.
fn scope(token: &MappedToken<'_>, opening: bool) -> Result<usize, Error> {
    token
        .relationships
        .iter()
        .find_map(|field| match field {
            Relationship::ScopeOpener(n) if opening => Some(*n),
            Relationship::ScopeCloser(n) if !opening => Some(*n),
            _ => None,
        })
        .ok_or_else(|| unsupported(token))
}

/// Restrict class bodies and modifier contexts to verified simple methods.
/// Properties, trait composition/adaptations, abstract method semicolons, keyword
/// method names and other unported declaration forms remain positioned errors.
fn class_members(tokens: &[MappedToken<'_>]) -> Result<(), Error> {
    for (owner, token) in tokens.iter().enumerate() {
        if matches!(token.scalar.name, "T_CLASS" | "T_TRAIT") {
            let end = scope(token, false)?;
            let mut cursor = next(tokens, scope(token, true)? + 1).unwrap_or(end);
            while cursor < end {
                while modifier(tokens[cursor].scalar.name) {
                    cursor =
                        next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[cursor]))?;
                }
                if tokens[cursor].scalar.name != "T_FUNCTION" {
                    return Err(unsupported(&tokens[cursor]));
                }
                if tokens[cursor].conditions.last().map(|(i, _)| *i) != Some(owner) {
                    return Err(unsupported(&tokens[cursor]));
                }
                cursor = next(tokens, scope(&tokens[cursor], false)? + 1).unwrap_or(end);
            }
        }
    }
    let mut cursor = 0;
    while let Some(start) = next(tokens, cursor) {
        if !modifier(tokens[start].scalar.name) {
            cursor = start + 1;
            continue;
        }
        let mut target = next(tokens, start + 1).ok_or_else(|| unsupported(&tokens[start]))?;
        while modifier(tokens[target].scalar.name) {
            target = next(tokens, target + 1).ok_or_else(|| unsupported(&tokens[start]))?;
        }
        for token in tokens[start..target]
            .iter()
            .filter(|token| modifier(token.scalar.name))
        {
            let allowed = match tokens[target].scalar.name {
                "T_CLASS" => matches!(token.scalar.name, "T_FINAL" | "T_ABSTRACT" | "T_READONLY"),
                "T_FUNCTION" => {
                    token.scalar.name != "T_READONLY"
                        && token
                            .conditions
                            .last()
                            .is_some_and(|(_, code)| matches!(code, Code::Native(336 | 337)))
                }
                _ => false,
            };
            if !allowed {
                return Err(unsupported(token));
            }
        }
        cursor = target + 1;
    }
    Ok(())
}

/// Identify admitted class/method modifiers, before validating their declaration context.
fn modifier(name: &str) -> bool {
    matches!(
        name,
        "T_PUBLIC"
            | "T_PROTECTED"
            | "T_PRIVATE"
            | "T_STATIC"
            | "T_FINAL"
            | "T_ABSTRACT"
            | "T_READONLY"
    )
}

/// Translate PHP.php's reverse additional pass for admitted square-bracket contexts.
/// Earlier lexical identities remain available separately. The reverse order matters
/// for dereferencing short-array literals whose closers have not been retokenized yet.
fn arrays(tokens: &mut [MappedToken<'_>]) -> Result<(), Error> {
    for i in (0..tokens.len()).rev() {
        if tokens[i].scalar.name != "T_OPEN_SQUARE_BRACKET" {
            continue;
        }
        let prior = (0..i).rev().find(|n| {
            !matches!(tokens[*n].scalar.name, "T_WHITESPACE" | "T_COMMENT")
                && tokens[*n].scalar.comment.is_none()
        });
        let short = prior.is_some_and(|n| {
            let token = &tokens[n];
            token
                .relationships
                .iter()
                .any(|r| matches!(r, Relationship::ScopeOpener(_)))
                || !matches!(
                    token.scalar.name,
                    "T_STRING"
                        | "T_NAME_QUALIFIED"
                        | "T_NAME_FULLY_QUALIFIED"
                        | "T_NAME_RELATIVE"
                        | "T_CLOSE_SQUARE_BRACKET"
                        | "T_CLOSE_CURLY_BRACKET"
                        | "T_CLOSE_PARENTHESIS"
                        | "T_VARIABLE"
                        | "T_OBJECT_OPERATOR"
                        | "T_CONSTANT_ENCAPSED_STRING"
                )
        });
        if !short {
            continue;
        }
        let end = tokens[i]
            .relationships
            .iter()
            .find_map(|r| match r {
                Relationship::BracketCloser(n) => Some(*n),
                _ => None,
            })
            .ok_or_else(|| unsupported(&tokens[i]))?;
        if next(tokens, end + 1).is_some_and(|n| tokens[n].scalar.name == "T_EQUAL") {
            return Err(unsupported(&tokens[i]));
        }
        for (index, name, code) in [
            (i, "T_OPEN_SHORT_ARRAY", "PHPCS_T_OPEN_SHORT_ARRAY"),
            (end, "T_CLOSE_SHORT_ARRAY", "PHPCS_T_CLOSE_SHORT_ARRAY"),
        ] {
            let token = &mut tokens[index];
            let scalar = &mut token.scalar;
            token.lexical_identity = Some((scalar.name, scalar.code));
            scalar.name = name;
            scalar.code = Code::Custom(code);
        }
    }
    Ok(())
}
