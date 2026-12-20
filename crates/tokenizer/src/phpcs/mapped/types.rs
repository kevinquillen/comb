//! Flat ordinary, nullable, union and intersection type admission.
use super::{Code, Error, MappedToken, class_name, next, unsupported};

/// Return the token after an admitted type and record its atoms/operators.
/// Flat unions/intersections share one operator family. DNF, mixed operators,
/// nullable compounds, incomplete types and reference signatures fail closed.
/// Markers correspond one-for-one with established token maps. Marking does not
/// mutate lexical identities or resolve any type names.
///
/// # Errors
/// Returns positioned unsupported-context errors for unported or incomplete forms.
pub(super) fn end(
    tokens: &[MappedToken<'_>],
    start: usize,
    markers: &mut [bool],
) -> Result<usize, Error> {
    let mut cursor = start;
    let nullable = tokens[cursor].scalar.name == "T_NULLABLE";
    if nullable {
        markers[cursor] = true;
        cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[start]))?;
    }
    let mut operator = None;
    loop {
        if !atom(&tokens[cursor]) {
            return Err(unsupported(&tokens[cursor]));
        }
        markers[cursor] = true;
        cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[cursor]))?;
        let kind = tokens[cursor].scalar.name;
        if !matches!(kind, "T_BITWISE_OR" | "T_BITWISE_AND") {
            return Ok(cursor);
        }
        if nullable || operator.is_some_and(|previous| previous != kind) {
            return Err(unsupported(&tokens[cursor]));
        }
        operator = Some(kind);
        markers[cursor] = true;
        cursor = next(tokens, cursor + 1).ok_or_else(|| unsupported(&tokens[cursor]))?;
    }
}

/// Recognize admitted type atoms without treating their source spelling as executable.
fn atom(token: &MappedToken<'_>) -> bool {
    class_name(token)
        || matches!(
            token.scalar.name,
            "T_SELF" | "T_PARENT" | "T_STATIC" | "T_TRUE" | "T_FALSE" | "T_NULL" | "T_CALLABLE"
        )
}

/// Retokenize admitted type operators in place while preserving lexical identities/order.
pub(super) fn retokenize(tokens: &mut [MappedToken<'_>], markers: &[bool]) {
    for (token, admitted) in tokens.iter_mut().zip(markers) {
        if !admitted {
            continue;
        }
        let (name, code) = match token.scalar.name {
            "T_BITWISE_OR" => ("T_TYPE_UNION", "PHPCS_T_TYPE_UNION"),
            "T_BITWISE_AND" => ("T_TYPE_INTERSECTION", "PHPCS_T_TYPE_INTERSECTION"),
            _ => continue,
        };
        token.lexical_identity = Some((token.scalar.name, token.scalar.code));
        token.scalar.name = name;
        token.scalar.code = Code::Custom(code);
    }
}
