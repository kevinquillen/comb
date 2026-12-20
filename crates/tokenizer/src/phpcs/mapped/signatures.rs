//! Ordinary function/closure parameter lists and bounded returns, without execution.
use super::{Error, MappedToken, Relationship, closer, members, next, types, unsupported};

/// Validate an admitted function/closure signature and locate its following curly body.
/// Ordinary/nullable/flat compound types, variables, admitted defaults and trailing commas
/// and final variadic parameters without defaults are supported. References, promotion,
/// DNF types and semicolon
/// methods remain errors. Relationship indexes are established before this pass.
pub(super) fn body(
    tokens: &[MappedToken<'_>],
    owner: usize,
    markers: &mut [bool],
) -> Result<usize, Error> {
    let step = |start| next(tokens, start).ok_or_else(|| unsupported(&tokens[owner]));
    let open = tokens[owner]
        .relationships
        .iter()
        .find_map(|r| match r {
            Relationship::ParenthesisOpener(n) => Some(*n),
            _ => None,
        })
        .ok_or_else(|| unsupported(&tokens[owner]))?;
    let close = closer(&tokens[owner])?;
    let mut cursor = step(open + 1)?;
    while cursor < close {
        if !matches!(tokens[cursor].scalar.name, "T_VARIABLE" | "T_ELLIPSIS") {
            cursor = types::end(tokens, cursor, markers)?;
        }
        let variadic = tokens[cursor].scalar.name == "T_ELLIPSIS";
        if variadic {
            markers[cursor] = true;
            cursor = step(cursor + 1)?;
        }
        if tokens[cursor].scalar.name != "T_VARIABLE" {
            return Err(unsupported(&tokens[cursor]));
        }
        cursor = step(cursor + 1)?;
        if tokens[cursor].scalar.name == "T_EQUAL" {
            if variadic {
                return Err(unsupported(&tokens[cursor]));
            }
            cursor = members::default_end(tokens, step(cursor + 1)?, close)?;
        }
        if cursor == close {
            break;
        }
        if tokens[cursor].scalar.name != "T_COMMA" {
            return Err(unsupported(&tokens[cursor]));
        }
        cursor = step(cursor + 1)?;
        if variadic && cursor != close {
            return Err(unsupported(&tokens[cursor]));
        }
    }
    cursor = step(close + 1)?;
    if tokens[cursor].scalar.name == "T_COLON" {
        markers[cursor] = true;
        cursor = types::end(tokens, step(cursor + 1)?, markers)?;
    }
    Ok(cursor)
}
