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
turning local names into PHPCS settings. The existing xsi-spelled setting views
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

Unbound/reserved or empty prefixed bindings and complete namespace diagnostic recovery remain unsupported.
Default namespace resets are supported. Other unsupported XML, alternate encodings/versions and
unverified lexical grammar still fail explicitly. XML schemas are not validated
or fetched. This is scoped input/planning parity, not native analysis, full libxml
or ecosystem parity, or a completed M1 gate. Filesystem/startup and complete
platform/environment acceptance remain open. Live oracle evidence is Linux only.

## Follow-up: opaque xsi URIs

The root xsi URI restriction was removed after seven additional SimpleXML layouts
produced 14 native mismatches and two planning layouts produced four mismatches.
PHPCS does not require the conventional schema URI for this prefix. Namespaces
with other URIs, escaped URI bytes, declaration order, child rebindings and aliases
retain the same unqualified PHPCS settings and mode behavior. A warning about URI
syntax can still yield a parsed SimpleXML object; the reviewed warning case is
model-only evidence and does not establish complete namespace warning parity.

SchemaNamespace and SchemaLocation retain compatibility views of the root
xmlns:xsi and xsi:noNamespaceSchemaLocation spellings, with the exact same Value
and source origin as the ordered namespace metadata. Their names do not imply
schema validation, URI interpretation or unqualified PHPCS semantics. The native
process regression references a PHP sentinel as the schema location and reaches
only the unavailable-analysis boundary without executing it or changing bytes.
Unbound, empty-prefixed and reserved bindings still fail explicitly. Raw metadata,
legacy views and spans have native-unit evidence; the oracle compares unqualified
settings/children/mode and actual planning. Compact baseline/final provenance is in
[xml-startup-compatibility.json](../../compatibility/baselines/xml-startup-compatibility.json).

## Follow-up: Unicode namespace names

Namespace prefixes and qualified attribute local names now use XML 1.0 Fifth
Edition name ranges with the namespace colon excluded. Initial and continuation
characters have distinct rules. The implementation retains original UTF-8 bytes,
code points and lexical ranges. It applies the existing namespace binding checks
and keeps qualified attributes as metadata.

Forty-two new model layouts cover Unicode range endpoints, continuation-only
characters, inherited/rebound prefixes, declaration order and invalid initials.
They exposed 84 initial mismatches. One include/argument layout exposed two more.
Malformed name grammar now produces a typed Malformed error. Reserved/empty/unbound
binding boundaries remain open, along with full namespace
CLI diagnostic mapping. The model compares structural settings and parse validity;
exact metadata names/ranges have native assertions. A native process regression
keeps schema sentinel bytes untouched with PHP absent from PATH.

The grammar references are [XML name productions](https://www.w3.org/TR/REC-xml/#NT-NameStartChar)
and [namespace NCNames](https://www.w3.org/TR/REC-xml-names/#NT-NCName). The behavioral
comparison remains pinned PHPCS and its SimpleXML runtime.

## Follow-up: qualified roots and inert child subtrees

The pinned Ruleset reader uses ordinary SimpleXML child/property lookup. Bound
prefixed child elements are outside that view even when their URI equals the
parent's default namespace URI. A bound prefixed ruleset root still exposes its
ordinary children. Native parsing now reproduces those distinctions without
discarding the input: Directive retains its raw xml_name, and prefixed children
and all descendants carry Kind::NamespaceMetadata. All attributes on those nodes
remain ordered namespace_attributes metadata, including ordinary attributes. Raw
source and origin ranges preserve their position among ordinary directives.

Directive::semantic_children provides the ordinary view used by include planning,
arguments, patterns, overrides and property arrays. Hidden autoload, INI, config,
file and rule elements therefore have no native execution/configuration effect.
Unknown unprefixed descendants inside an inert subtree are retained metadata;
unknown ordinary directives outside it still fail explicitly. Inert subtrees must
still be well-formed, use valid names and bound prefixes, and obey all existing
source/depth/node limits. Their ordinary attributes count toward the existing
100,000 cumulative metadata-attribute budget. DTDs and entity loading stay disabled.

This adds a Directive field and Kind variant, a Rust source API break for external
struct literals and exhaustive matches. Kind::xml_name returns the documented
#namespace-metadata role marker for inert nodes; Directive::xml_name contains the
actual QName. Semantic lookup does not infer behavior from that marker or URI.

Fourteen model layouts initially produced 28 native mismatches; seven actual
planning layouts produced 14. Both oracle-only baselines passed. Model projection
compares ordinary fields and validity, while native regressions verify raw
metadata names/attributes/ranges, scope restoration, malformed input and resource
limits. A no-PHP CLI test keeps a PHP sentinel unexecuted and bytes unchanged.
Full namespace warning/recovery and CLI diagnostics remain open. Compact evidence:
[qualified-elements.json](../../compatibility/baselines/qualified-elements.json).


## Follow-up: scoped qualified diagnostics

Reviewed qualified tag, duplicate-attribute and mixed lexical errors now have
mapped PHPCS output. Namespace warning/error recovery and broader URI/attribute
forms remain incomplete. [ADR 0046](0046-qualified-xml-diagnostics.md) describes
the conservative diagnostic guard and its unchanged acceptance boundary.
