//! Braced foreach admission over the established PHPCS delimiter and scope maps.
use super::{Error, MappedToken, closer, next, unsupported};

/// Locate a foreach body after a bounded source/as/variable-target header.
/// Ordinary value, key/value and reference-value targets are admitted. Destructuring,
/// dynamic targets, incomplete headers and unbraced/alternate forms fail closed.
/// This checks token shape only; iteration and binding never occur.
pub(super) fn body(tokens: &[MappedToken<'_>], owner: usize) -> Result<usize, Error> {
    let step = |i| next(tokens, i).ok_or_else(|| unsupported(&tokens[owner]));
    let open = step(owner + 1)?;
    let close = closer(&tokens[owner])?;
    let source = step(open + 1)?;
    let mut aliases = (open + 1..close).filter(|i| tokens[*i].scalar.name == "T_AS");
    let alias = aliases.next().ok_or_else(|| unsupported(&tokens[owner]))?;
    if source == alias || aliases.next().is_some() {
        return Err(unsupported(&tokens[owner]));
    }
    let mut cursor = step(alias + 1)?;
    let reference = tokens[cursor].scalar.name == "T_BITWISE_AND";
    if reference {
        cursor = step(cursor + 1)?;
    }
    if tokens[cursor].scalar.name != "T_VARIABLE" {
        return Err(unsupported(&tokens[cursor]));
    }
    cursor = step(cursor + 1)?;
    if tokens[cursor].scalar.name == "T_DOUBLE_ARROW" && !reference {
        cursor = step(cursor + 1)?;
        if tokens[cursor].scalar.name == "T_BITWISE_AND" {
            cursor = step(cursor + 1)?;
        }
        if tokens[cursor].scalar.name != "T_VARIABLE" {
            return Err(unsupported(&tokens[cursor]));
        }
        cursor = step(cursor + 1)?;
    }
    if cursor != close {
        return Err(unsupported(&tokens[cursor]));
    }
    step(close + 1)
}
