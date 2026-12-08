//! Property declaration metadata, without native sniff schemas or object mutation.
pub use super::values::{Array, Key, Value};
use crate::Origin;

/// Upstream declaration scope, retained for later schema-aware property binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Sniff,
    Standard,
}

/// One current property declaration; extend is present only for array declarations.
#[derive(Clone, Debug)]
pub struct Property {
    pub name: Key,
    pub value: Value,
    pub scope: Scope,
    pub extend: Option<bool>,
    pub origin: Origin,
}

/// Shared rule table aliases, retained for callers of the property-only API.
pub use super::rules::{Error, Table, Target};
