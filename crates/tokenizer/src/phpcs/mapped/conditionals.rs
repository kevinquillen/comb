//! Braced conditional scope admission over established PHPCS delimiter maps.
use super::{Error, MappedToken, Relationship, closer, next, unsupported};

/// Locate a nonempty if/elseif predicate's following body; unbraced forms fail closed.
pub(super) fn body(tokens: &[MappedToken<'_>], owner: usize) -> Result<usize, Error> {
    let open = next(tokens, owner + 1).ok_or_else(|| unsupported(&tokens[owner]))?;
    let close = closer(&tokens[owner])?;
    if next(tokens, open + 1) == Some(close) {
        return Err(unsupported(&tokens[owner]));
    }
    next(tokens, close + 1).ok_or_else(|| unsupported(&tokens[owner]))
}

/// Require elseif/else to follow the completed braced if/elseif in the same chain.
/// Separate `else if`, alternate syntax and unbraced/shared-closer forms are not admitted.
pub(super) fn branches(tokens: &[MappedToken<'_>]) -> Result<(), Error> {
    let mut previous: Option<usize> = None;
    for (i, token) in tokens.iter().enumerate() {
        if token.scalar.comment.is_some()
            || matches!(token.scalar.name, "T_WHITESPACE" | "T_COMMENT")
        {
            continue;
        }
        if matches!(token.scalar.name, "T_ELSEIF" | "T_ELSE") {
            let prior = previous.ok_or_else(|| unsupported(token))?;
            let valid=tokens[prior].scalar.name=="T_CLOSE_CURLY_BRACKET" && tokens[prior].relationships.iter().any(|r|
                matches!(r,Relationship::ScopeCondition(owner) if matches!(tokens[*owner].scalar.name,"T_IF" | "T_ELSEIF")));
            if !valid {
                return Err(unsupported(token));
            }
        }
        previous = Some(i);
    }
    Ok(())
}
