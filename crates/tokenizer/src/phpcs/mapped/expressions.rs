//! Bounded construct/expression admission over token maps; source never executes.
use super::{Error, MappedToken, closer, next, unsupported};

/// Require nonempty construct/loading operands, bounded globals and ordinary class access.
/// Ordinary names, self/parent/static and variable classes support ordinary names
/// or variable members. Dynamic braces and contextual keyword names fail closed.
/// Declaration markers distinguish variadic parameters from expression ellipses.
pub(super) fn validate(tokens: &[MappedToken<'_>], admitted: &[bool]) -> Result<(), Error> {
    let mut previous: Option<usize> = None;
    for (index, token) in tokens.iter().enumerate() {
        if token.scalar.comment.is_some()
            || matches!(token.scalar.name, "T_WHITESPACE" | "T_COMMENT")
        {
            continue;
        }
        if token.scalar.name == "T_ELLIPSIS" && !admitted[index] {
            let left = previous.ok_or_else(|| unsupported(token))?;
            let right = next(tokens, index + 1).ok_or_else(|| unsupported(token))?;
            if !matches!(
                tokens[left].scalar.name,
                "T_OPEN_PARENTHESIS" | "T_OPEN_SHORT_ARRAY" | "T_COMMA"
            ) || matches!(
                tokens[right].scalar.name,
                "T_COMMA"
                    | "T_SEMICOLON"
                    | "T_CLOSE_SHORT_ARRAY"
                    | "T_CLOSE_SQUARE_BRACKET"
                    | "T_CLOSE_CURLY_BRACKET"
            ) || (tokens[right].scalar.name == "T_CLOSE_PARENTHESIS"
                && tokens[left].scalar.name != "T_OPEN_PARENTHESIS")
            {
                return Err(unsupported(token));
            }
        }
        if matches!(token.scalar.name, "T_EMPTY" | "T_ISSET" | "T_UNSET") {
            let open = next(tokens, index + 1).ok_or_else(|| unsupported(token))?;
            if next(tokens, open + 1) == Some(closer(token)?) {
                return Err(unsupported(token));
            }
        }
        if token.scalar.name == "T_GLOBAL" {
            validate_global(tokens, index)?;
        }
        if matches!(
            token.scalar.name,
            "T_REQUIRE" | "T_REQUIRE_ONCE" | "T_INCLUDE" | "T_INCLUDE_ONCE"
        ) {
            let operand = next(tokens, index + 1).ok_or_else(|| unsupported(token))?;
            if matches!(
                tokens[operand].scalar.name,
                "T_SEMICOLON"
                    | "T_COMMA"
                    | "T_CLOSE_PARENTHESIS"
                    | "T_CLOSE_CURLY_BRACKET"
                    | "T_CLOSE_TAG"
            ) || (tokens[operand].scalar.name == "T_OPEN_PARENTHESIS"
                && next(tokens, operand + 1)
                    .is_some_and(|i| tokens[i].scalar.name == "T_CLOSE_PARENTHESIS"))
            {
                return Err(unsupported(token));
            }
        }
        if token.scalar.name == "T_NEW" {
            let target = next(tokens, index + 1).ok_or_else(|| unsupported(token))?;
            if !matches!(
                tokens[target].scalar.name,
                "T_STRING"
                    | "T_NAME_QUALIFIED"
                    | "T_NAME_FULLY_QUALIFIED"
                    | "T_NAME_RELATIVE"
                    | "T_SELF"
                    | "T_PARENT"
                    | "T_STATIC"
            ) || next(tokens, target + 1).is_some_and(|after| {
                matches!(
                    tokens[after].scalar.name,
                    "T_DOUBLE_COLON" | "T_OBJECT_OPERATOR"
                )
            }) {
                return Err(unsupported(token));
            }
        }
        if token.scalar.name == "T_DOUBLE_COLON" {
            let left = previous.ok_or_else(|| unsupported(token))?;
            let right = next(tokens, index + 1).ok_or_else(|| unsupported(token))?;
            if !matches!(
                tokens[left].scalar.name,
                "T_STRING"
                    | "T_NAME_QUALIFIED"
                    | "T_NAME_FULLY_QUALIFIED"
                    | "T_NAME_RELATIVE"
                    | "T_SELF"
                    | "T_PARENT"
                    | "T_STATIC"
                    | "T_VARIABLE"
            ) || !matches!(tokens[right].scalar.name, "T_STRING" | "T_VARIABLE")
            {
                return Err(unsupported(token));
            }
        }
        previous = Some(index);
    }
    Ok(())
}

/// Recognize late-static construction without confusing it with a declaration modifier.
pub(super) fn constructed_static(tokens: &[MappedToken<'_>], index: usize) -> bool {
    tokens[..index]
        .iter()
        .rev()
        .find(|token| {
            token.scalar.comment.is_none()
                && !matches!(token.scalar.name, "T_WHITESPACE" | "T_COMMENT")
        })
        .is_some_and(|token| token.scalar.name == "T_NEW")
}

/// Admit a semicolon-terminated list of ordinary global variables without binding them.
/// Dynamic globals and incomplete or mixed declarations return a positioned error.
fn validate_global(tokens: &[MappedToken<'_>], owner: usize) -> Result<(), Error> {
    let mut cursor = next(tokens, owner + 1).ok_or_else(|| unsupported(&tokens[owner]))?;
    loop {
        if tokens[cursor].scalar.name != "T_VARIABLE" {
            return Err(unsupported(&tokens[cursor]));
        }
        cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[owner]))?;
        match tokens[cursor].scalar.name {
            "T_SEMICOLON" => return Ok(()),
            "T_COMMA" => {
                cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[owner]))?
            }
            _ => return Err(unsupported(&tokens[cursor])),
        }
    }
}
