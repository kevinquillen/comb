//! Deferred XML argument selection; no CLI settings or process state are applied.
use super::{Document, Kind, Mode, SettingName};
use crate::Origin;
use std::{collections::BTreeMap, path::PathBuf, sync::Arc};

/// One source-aware argv token or conditional XML file token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedArgument {
    pub token: Vec<u8>,
    pub origin: Origin,
}

/// A document's deferred Config call recipe, after its includes.
///
/// Ordinary arguments are selected before includes. File defaults are unfiltered
/// raw file text: append all of them after arguments only when effective files are
/// empty before this batch. Their mode flags do not apply, matching upstream.
/// Use settings::apply_plan to evaluate eligibility with the initial CLI state.
/// Standard context captures config after includes, sharing immutable path bytes.
/// Names are enumerated only when a nonempty standard option is actually reached.
#[derive(Debug)]
pub struct ArgumentBatch {
    pub standard_context: StandardContext,
    pub cwd: PathBuf,
    pub depth: usize,
    pub arguments: Vec<SelectedArgument>,
    pub file_defaults: Vec<SelectedArgument>,
}

/// Installation and installed-path data at a deferred XML batch's application phase.
///
/// Dot paths use installation; bare paths use the batch cwd when applied. Config
/// text is shared across batches without copying large settings repeatedly. This
/// is a config snapshot, not a filesystem snapshot or a loaded standard registry.
#[derive(Clone, Debug)]
pub struct StandardContext {
    pub installation: PathBuf,
    pub installed_paths: Option<Arc<str>>,
}

/// Per-plan depth history; equal-depth selections remain ordered duplicates.
#[derive(Default)]
pub struct Selector {
    seen: BTreeMap<Vec<u8>, usize>,
}

impl Selector {
    /// Select raw argv tokens at the pre-include phase of one document visit.
    ///
    /// A shallower selection protects its canonical setting key from deeper
    /// documents. Equal-depth occurrences remain ordered, including duplicates;
    /// this phase does not choose an effective scalar value. Short clusters are
    /// filtered byte by byte using the pinned five-entry alias table. Presence
    /// of name selects long syntax even when empty; missing and empty values
    /// remain distinct. No flag validation, coercion, PHP, I/O or Config effects
    /// occur. Callers must apply the resulting batch after its included documents.
    /// The source document and its original directive bytes are not modified.
    ///
    /// ```
    /// use comb_config::ruleset::{Mode, arguments::Selector, parse};
    /// let doc = parse(std::path::Path::new("ruleset.xml"),
    ///     b"<ruleset><arg name='colors'/><arg name='no-colors'/></ruleset>")?;
    /// let args = Selector::default().select(&doc, Mode::Check, 0);
    /// assert_eq!(args.len(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn select(
        &mut self,
        document: &Document,
        mode: Mode,
        depth: usize,
    ) -> Vec<SelectedArgument> {
        let mut selected = Vec::new();
        for directive in document.root.semantic_children() {
            if directive.kind != Kind::Argument || !directive.applies_to(mode) {
                continue;
            }
            let value = directive.setting(SettingName::Value);
            let token = if let Some(name) = directive.setting(SettingName::Name) {
                if !self.accept(&name.decoded, depth) {
                    continue;
                }
                let mut token = b"--".to_vec();
                token.extend_from_slice(&name.decoded);
                if let Some(value) = value {
                    token.push(b'=');
                    token.extend_from_slice(&value.decoded);
                }
                token
            } else {
                let mut token = vec![b'-'];
                if let Some(value) = value {
                    for byte in &value.decoded {
                        if self.accept(std::slice::from_ref(byte), depth) {
                            token.push(*byte);
                        }
                    }
                }
                if token.len() == 1 {
                    continue;
                }
                token
            };
            selected.push(SelectedArgument {
                token,
                origin: directive.origin.clone(),
            });
        }
        selected
    }

    /// Record accepted depth using exactly Config::CLI_FLAGS_TO_SETTING_NAME.
    fn accept(&mut self, flag: &[u8], depth: usize) -> bool {
        let key: &[u8] = match flag {
            b"n" | b"w" | b"warning-severity" => b"warningSeverity",
            b"no-colors" => b"colors",
            b"no-cache" => b"cache",
            other => other,
        };
        if self.seen.get(key).is_some_and(|previous| *previous < depth) {
            return false;
        }
        self.seen.insert(key.to_vec(), depth);
        true
    }
}

/// Restrict planning to deferred flags that cannot change XML/reference traversal.
/// All tokens still need Config validation and value application before execution.
pub(super) fn supported(directive: &super::Directive) -> bool {
    if directive.semantic_children().next().is_some() {
        return false;
    }
    if let Some(name) = directive.setting(SettingName::Name) {
        matches!(
            name.decoded.as_slice(),
            b"colors"
                | b"no-colors"
                | b"cache"
                | b"no-cache"
                | b"report-width"
                | b"tab-width"
                | b"parallel"
                | b"severity"
                | b"error-severity"
                | b"warning-severity"
                | b"extensions"
                | b"file-list"
                | b"stdin-path"
                | b"report"
                | b"encoding"
                | b"standard"
                | b"sniffs"
                | b"exclude"
                | b"generator"
                | b"filter"
                | b"bootstrap"
                | b"ignore"
                | b"basepath"
                | b"suffix"
                | b"ignore-annotations"
        ) || name.decoded.starts_with(b"report-")
    } else {
        directive.setting(SettingName::Value).is_none_or(|value| {
            value
                .decoded
                .iter()
                .all(|byte| b"psqvnwmlae".contains(byte))
        })
    }
}

/// Admit passive file tokens while rejecting operations outside native planning.
/// Paths, supported switches and unknown long options are safe to defer; known
/// executable/traversal/early-exit options fail closed before any rule expansion.
pub(super) fn file_supported(directive: &super::Directive) -> bool {
    let token = directive.text.decoded.as_slice();
    if let Some(long) = token.strip_prefix(b"--") {
        let name = long.split(|b| *b == b'=').next().unwrap_or_default();
        matches!(
            name,
            b"report"
                | b"encoding"
                | b"standard"
                | b"sniffs"
                | b"exclude"
                | b"generator"
                | b"filter"
                | b"bootstrap"
                | b"ignore"
                | b"basepath"
                | b"suffix"
                | b"ignore-annotations"
        ) || name.starts_with(b"report-")
            || !super::settings::unsupported_long(name)
    } else if token == b"-" || !token.starts_with(b"-") {
        true
    } else {
        token[1..].iter().all(|byte| b"psqvnwmlae-".contains(byte))
    }
}
