//! Ordered pattern declarations before regex compilation or path matching.
use super::{properties::Key, rules::Override};
use crate::Origin;

/// One raw pattern and its type; neither text nor explicit type is trimmed.
#[derive(Clone, Debug)]
pub struct Pattern {
    pub key: Key,
    pub kind: Vec<u8>,
    pub origin: Origin,
}

/// Upstream's ignore map mixes global strings with per-rule pattern arrays.
#[derive(Clone, Debug)]
pub enum Value {
    Global(Override<Vec<u8>>),
    Rule(Vec<Pattern>),
}

/// One ordered PHP integer/string map entry.
#[derive(Clone, Debug)]
pub struct Entry {
    pub key: Key,
    pub value: Value,
}

/// Raw ignore/include maps; their presence does not enable file filtering.
#[derive(Clone, Debug, Default)]
pub struct Table {
    pub ignore: Vec<Entry>,
    pub include: Vec<Entry>,
}

impl Table {
    /// Replace a global scalar in place, including a previous rule map at that key.
    pub(super) fn insert_global(&mut self, pattern: Pattern) {
        let entry = Entry {
            key: pattern.key,
            value: Value::Global(Override {
                value: pattern.kind,
                origin: pattern.origin,
            }),
        };
        if let Some(old) = self.ignore.iter_mut().find(|old| old.key == entry.key) {
            *old = entry;
        } else {
            self.ignore.push(entry);
        }
    }

    /// Insert a rule pattern without approximating PHP string-offset mutation.
    pub(super) fn insert_rule(
        &mut self,
        code: &[u8],
        pattern: Pattern,
        include: bool,
    ) -> Result<(), super::rules::Error> {
        let entries = if include {
            &mut self.include
        } else {
            &mut self.ignore
        };
        let key = Key::from_bytes(code);
        let index = entries
            .iter()
            .position(|entry| entry.key == key)
            .unwrap_or_else(|| {
                entries.push(Entry {
                    key,
                    value: Value::Rule(Vec::new()),
                });
                entries.len() - 1
            });
        let Value::Rule(patterns) = &mut entries[index].value else {
            return Err(super::rules::Error::Unsupported(
                "a global ignore pattern occupies this rule target",
            ));
        };
        if let Some(old) = patterns.iter_mut().find(|old| old.key == pattern.key) {
            *old = pattern;
        } else {
            patterns.push(pattern);
        }
        Ok(())
    }
}

/// Decode declaration metadata without trimming, validating or compiling a regex.
pub(super) fn declaration(directive: &super::Directive) -> Result<Pattern, super::rules::Error> {
    if !matches!(
        directive.kind,
        super::Kind::ExcludePattern | super::Kind::IncludePattern
    ) || directive.semantic_children().next().is_some()
    {
        return Err(super::rules::Error::Unsupported(
            "pattern declarations must be leaf include/exclude-pattern nodes",
        ));
    }
    Ok(Pattern {
        key: Key::from_bytes(&directive.text.decoded),
        kind: directive
            .setting(super::SettingName::Type)
            .map_or_else(|| b"absolute".to_vec(), |v| v.decoded.clone()),
        origin: directive.origin.clone(),
    })
}
