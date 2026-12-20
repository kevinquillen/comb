//! Named construction and ordinary scope-resolution admission; source never executes.
use super::{Error, MappedToken, next, unsupported};

/// Require named constructor targets and supported class/member shapes around double colons.
/// Ordinary names, self/parent/static and variable classes support ordinary names
/// or variable members. Dynamic braces and contextual keyword names fail closed.
pub(super) fn validate(tokens: &[MappedToken<'_>]) -> Result<(), Error> {
    let mut previous: Option<usize> = None;
    for (index, token) in tokens.iter().enumerate() {
        if token.scalar.comment.is_some()
            || matches!(token.scalar.name, "T_WHITESPACE" | "T_COMMENT")
        {
            continue;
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
