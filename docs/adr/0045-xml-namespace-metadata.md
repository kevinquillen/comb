# ADR 0045: Scoped XML namespace attribute metadata

Status: Accepted

## Context

Pinned PHPCS reads unqualified settings and children through SimpleXML. Namespace
declarations and bound qualified attributes are absent from its ordinary attribute
view. The input adapter previously admitted only the canonical root xsi spelling,
rejecting valid schema-prefix aliases, unused declarations, default namespaces and
qualified metadata. Thirteen model layouts produced 26 native mismatches; three
planning layouts produced six more before implementation.

Namespace warnings are not automatically XML rejection. The pinned oracle accepts
the reviewed invalid-URI and expanded-name duplicate cases while omitting their
qualified metadata from the ordinary settings projection. Unbound prefixes behave
differently and remain explicitly unsupported in this slice.

## Decision

Add ordered NamespaceAttribute metadata to Directive. Each entry retains the exact
attribute name, decoded value and original lexical value range. Keep default and
prefixed declarations, schema aliases and other bound qualified attributes without
turning local names into PHPCS settings. The existing canonical xsi setting views
remain available for compatibility; they refer to the same source values and are
not additional directives. Original value origins preserve interleaving with
ordinary settings, and Document::source retains the complete input.

Validate declarations across the entire start tag before checking attribute prefix
presence, so declaration order does not affect acceptance. Track scoped prefix
counts without cloning ancestor URI maps. Enter after complete start-tag validation;
leave on both empty and ordinary closing tags. Rebinding remains visible in the
retained metadata, and a child's declaration cannot leak to a sibling. The xml
prefix has its built-in binding. URI values are opaque data, never schema loaders,
entity resolvers, PHP namespaces or executable extension selectors. The unqualified
PHPCS namespace setting retains its separate existing meaning.

Check attribute duplicates with an ordered set before the metadata pass, retaining
syntax checks without quadratic duplicate scans on large qualified attribute sets.
Limits are 100,000 attributes per element and 100,000 cumulative namespace metadata
attributes per document, in addition to existing byte/depth/node bounds. Exceeding
limits returns a typed failure without a partial document or persistent state.

## Verification

The actual SimpleXML/Ruleset model oracle verifies thirteen layouts in both modes:
unused/default/reset/rebound/inherited declarations, schema aliases, declaration
order, built-in xml attributes, qualified controls and warning cases. Its projection
compares unqualified settings, text, children, mode predicates and property form;
it does not independently compare Rust namespace metadata or source ranges.
Native tests verify qualified names, declaration order, decoded/lexical values,
source retention, scope restoration and cumulative resource failure.

Actual processRuleset planning verifies namespace metadata across includes,
configuration/argument precedence, default namespace resets and mode attributes.
A native process test reaches the existing unavailable-analysis boundary with PHP
absent from PATH; schema sentinel bytes remain unchanged and are not executed.
No schema, source extension or network resource is loaded by namespace handling.

## Rust API change

Directive now has a namespace_attributes field. External struct literals must
supply it, and exhaustive destructuring must account for it. This is a Rust source
API break, identified in the commit and PR. Parsed callers can inspect the new
metadata; the public parse and setting lookup signatures remain unchanged.

## Remaining boundary

Qualified element names, non-ASCII qualified names, unbound/reserved or empty
prefixed bindings and complete namespace diagnostic recovery remain unsupported.
Default namespace resets are supported. The prior canonical root xsi binding
restriction remains. Other unsupported XML, alternate encodings/versions and
unverified lexical grammar still fail explicitly. XML schemas are not validated
or fetched. This is scoped input/planning parity, not native analysis, full libxml
or ecosystem parity, or a completed M1 gate. Filesystem/startup and complete
platform/environment acceptance remain open. Live oracle evidence is Linux only.
