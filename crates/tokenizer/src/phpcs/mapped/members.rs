//! Bounded member declarations within already mapped class/trait scopes.
use super::{Code, Error, MappedToken, Relationship, next, scope, unsupported};

/// Admit ordinary methods, bounded typed properties and untyped constants in class bodies.
/// Modifiers are accepted only in the verified declaration context; defaults reuse
/// the admitted literal/array token profile. No source or initializer executes.
pub(super) fn validate(tokens: &[MappedToken<'_>], markers: &mut [bool]) -> Result<(), Error> {
    let mut admitted = vec![false; tokens.len()];
    for (owner, token) in tokens.iter().enumerate() {
        if token.scalar.name == "T_CONST"
            && !token
                .conditions
                .last()
                .is_some_and(|(_, code)| matches!(code, Code::Native(336 | 337)))
        {
            return Err(unsupported(token));
        }
        if !matches!(token.scalar.name, "T_CLASS" | "T_TRAIT") {
            continue;
        }
        let end = scope(token, false)?;
        let mut cursor = next(tokens, scope(token, true)? + 1).unwrap_or(end);
        while cursor < end {
            let start = cursor;
            while modifier(tokens[cursor].scalar.name) {
                cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[cursor]))?;
            }
            let target = cursor;
            let method = tokens[target].scalar.name == "T_FUNCTION";
            let constant = tokens[target].scalar.name == "T_CONST";
            for i in start..target {
                if !modifier(tokens[i].scalar.name) {
                    continue;
                }
                let allowed = if method {
                    tokens[i].scalar.name != "T_READONLY"
                } else if constant {
                    matches!(
                        tokens[i].scalar.name,
                        "T_PUBLIC" | "T_PROTECTED" | "T_PRIVATE" | "T_FINAL"
                    )
                } else {
                    !matches!(tokens[i].scalar.name, "T_FINAL" | "T_ABSTRACT")
                };
                if !allowed {
                    return Err(unsupported(&tokens[i]));
                }
                admitted[i] = true;
            }
            if method {
                if tokens[target].conditions.last().map(|(i, _)| *i) != Some(owner) {
                    return Err(unsupported(&tokens[target]));
                }
                cursor = next(tokens, scope(&tokens[target], false)? + 1).unwrap_or(end);
                continue;
            }
            if constant {
                cursor = step(tokens, cursor + 1)?;
            } else {
                if start == target {
                    return Err(unsupported(&tokens[target]));
                }
                if tokens[cursor].scalar.name != "T_VARIABLE" {
                    cursor = super::types::end(tokens, cursor, markers)?;
                }
            }
            loop {
                let expected = if constant { "T_STRING" } else { "T_VARIABLE" };
                if tokens[cursor].scalar.name != expected {
                    return Err(unsupported(&tokens[cursor]));
                }
                cursor = step(tokens, cursor + 1)?;
                if tokens[cursor].scalar.name == "T_EQUAL" {
                    cursor = default_end(tokens, step(tokens, cursor + 1)?, end)?;
                } else if constant {
                    return Err(unsupported(&tokens[cursor]));
                }
                match tokens[cursor].scalar.name {
                    "T_COMMA" => cursor = step(tokens, cursor + 1)?,
                    "T_SEMICOLON" => {
                        cursor = next(tokens, cursor + 1).unwrap_or(end);
                        break;
                    }
                    _ => return Err(unsupported(&tokens[cursor])),
                }
            }
        }
    }
    let mut cursor = 0;
    while let Some(start) = next(tokens, cursor) {
        if !modifier(tokens[start].scalar.name)
            || admitted[start]
            || (tokens[start].scalar.name == "T_STATIC"
                && (next(tokens, start + 1).is_some_and(|n| {
                    matches!(tokens[n].scalar.name, "T_DOUBLE_COLON" | "T_CLOSURE")
                }) || super::expressions::constructed_static(tokens, start)
                    || markers[start]))
        {
            cursor = start + 1;
            continue;
        }
        let mut target = step(tokens, start + 1)?;
        while modifier(tokens[target].scalar.name) {
            target = step(tokens, target + 1)?;
        }
        for token in tokens[start..target]
            .iter()
            .filter(|t| modifier(t.scalar.name))
        {
            if tokens[target].scalar.name != "T_CLASS"
                || !matches!(token.scalar.name, "T_FINAL" | "T_ABSTRACT" | "T_READONLY")
            {
                return Err(unsupported(token));
            }
        }
        cursor = target + 1;
    }
    Ok(())
}

/// Find the separator after an admitted literal or array initializer.
/// This bounds the token profile, not PHP expression validity. Calls, variables,
/// operators, closures, references and other unported defaults fail explicitly.
pub(super) fn default_end(
    tokens: &[MappedToken<'_>],
    start: usize,
    end: usize,
) -> Result<usize, Error> {
    let mut cursor = start;
    let mut closers = Vec::new();
    let mut value = false;
    while cursor < end {
        let token = &tokens[cursor];
        match token.scalar.name {
            "T_COMMA" | "T_SEMICOLON" if closers.is_empty() => {
                return if value {
                    Ok(cursor)
                } else {
                    Err(unsupported(token))
                };
            }
            "T_OPEN_SQUARE_BRACKET" => {
                let close = token
                    .relationships
                    .iter()
                    .find_map(|r| match r {
                        Relationship::BracketCloser(n) => Some(*n),
                        _ => None,
                    })
                    .ok_or_else(|| unsupported(token))?;
                closers.push(close);
                value = true;
            }
            "T_OPEN_PARENTHESIS" => {
                if !token.relationships.iter().any(|r| matches!(r,Relationship::ParenthesisOwner(n) if tokens[*n].scalar.name=="T_ARRAY")) {return Err(unsupported(token));}
                let close = token
                    .relationships
                    .iter()
                    .find_map(|r| match r {
                        Relationship::ParenthesisCloser(n) => *n,
                        _ => None,
                    })
                    .ok_or_else(|| unsupported(token))?;
                closers.push(close);
            }
            "T_CLOSE_SQUARE_BRACKET" | "T_CLOSE_PARENTHESIS" if closers.last() == Some(&cursor) => {
                closers.pop();
            }
            "T_COMMA" | "T_DOUBLE_ARROW" if !closers.is_empty() => (),
            "T_ARRAY"
            | "T_LNUMBER"
            | "T_DNUMBER"
            | "T_CONSTANT_ENCAPSED_STRING"
            | "T_TRUE"
            | "T_FALSE"
            | "T_NULL"
            | "T_STRING"
            | "T_NAME_QUALIFIED"
            | "T_NAME_FULLY_QUALIFIED"
            | "T_NAME_RELATIVE" => {
                value = true;
            }
            _ => return Err(unsupported(token)),
        }
        cursor = step(tokens, cursor + 1)?;
    }
    if value && closers.is_empty() {
        Ok(end)
    } else {
        Err(unsupported(&tokens[start]))
    }
}

/// Require a following meaningful token without exposing an out-of-range cursor.
fn step(tokens: &[MappedToken<'_>], start: usize) -> Result<usize, Error> {
    next(tokens, start).ok_or_else(|| Error::Unsupported {
        byte: tokens.last().map_or(0, |t| t.scalar.span.end),
    })
}

/// Identify declaration modifiers before their owning declaration is validated.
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
