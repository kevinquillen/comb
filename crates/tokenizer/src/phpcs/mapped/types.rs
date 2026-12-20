//! Admission of one ordinary, optionally nullable PHP type name.
use super::{Error, MappedToken, class_name, next, unsupported};

/// Return the next token after a single type; record admitted nullable markers.
/// Compound, DNF, literal and contextual keyword types remain unsupported.
pub(super) fn end(
    tokens: &[MappedToken<'_>],
    start: usize,
    markers: &mut [bool],
) -> Result<usize, Error> {
    let mut cursor = start;
    if tokens[cursor].scalar.name == "T_NULLABLE" {
        markers[cursor] = true;
        cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[start]))?;
    }
    if !class_name(&tokens[cursor]) {
        return Err(unsupported(&tokens[cursor]));
    }
    next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[cursor]))
}
