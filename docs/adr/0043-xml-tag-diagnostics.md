# ADR 0043: Ordered XML tag diagnostics

Status: Accepted

## Context

Pinned Ruleset::processRuleset preserves the ordered errors returned by libxml.
The prior document-start mapping held one static message and could not express
mismatch names, opening-tag lines or multiple errors. Nineteen reviewed layouts
first produced 38 native mismatches. Six boundary layouts expanded this to 50
mismatches across 25 layouts before the native fix was built.

## Decision

Retain an ordered private diagnostic list with owned message text. Public parser
error fields and the phpcs_message signature stay intact; malformed input still
rejects. Source offsets are also corrected for the BOM bug described below.
Move diagnostic recovery into a separate private module. It runs only after a
malformed native parse, never in place of the ordered XML adapter.

Over complete, verified lexical tokens, maintain an opening-tag stack. A closing
mismatch emits the opening name/line and closing name, then pops one opener.
Premature EOF names the innermost remaining opener only when no earlier diagnostic
exists. Content after the closed root produces an extra-content error at its first
non-whitespace token. Header EOL remains caller-selected; separators between
libxml detail messages are LF. The existing CLI supplies short usage and exit 16.

An incremental source cursor counts Unicode scalars, excludes an initial UTF-8 BOM
and advances the line only on raw LF. CR and tab each advance one column, following
the observed pinned errors rather than normalized XML content. Closing mismatches
use the position after the closing token; trailing content uses its start.

Recovery checks names, attribute syntax/duplicates and predefined/numeric entity
values. It deliberately leaves declarations, namespace contexts, incomplete lexical
tokens, unknown entities and invalid characters unmapped. DTDs and processing
instructions do not execute. Bounds are 128 active tags, 100,000 lexical events
and 100 diagnostics; exceeding a mapping bound returns no mapped list, preserving
the explicit native failure instead of truncating it. Existing source-byte limits
still apply. No dependency, PHP/libxml runtime or entity resolver is added.

## Verification

Twenty-five layouts compare actual PHPCS and PHPCBF streams, status and config
bytes. They cover unclosed roots/children, mismatched and recovered tags, multiple
errors, trailing roots/text, comments, CDATA, Unicode text/attributes, BOM, entities,
leading/trailing whitespace and LF/CR/CRLF. The expanded negative oracle path
admits only an exact reviewed malformed-tag corpus, with no executable directives
or references, alongside the prior tag-free inputs. It keeps the same fixed
selection, empty isolated catalog, source-copy and unchanged-input checks. Added
content or arbitrary XML is rejected by preflight.

Native tests assert message order, EOF suppression, CRLF headers with LF detail
separators, and fallback for unsupported syntax and excessive error lists. The
initial native regression failed before implementation. Earlier assertions that
unclosed/mismatched tags were unmapped are superseded by exact mapped assertions;
attribute/entity and unsupported-error rejection assertions remain intact.

## Original source offsets after a BOM

The final command comparison exposed two BOM column mismatches. quick-xml offsets
exclude the UTF-8 BOM; both the recovery cursor and the original XML adapter must
add its three bytes when indexing original source. A new valid BOM/empty-child
fixture also exposed two native acceptance mismatches against SimpleXML. The old
adapter misread the empty-tag marker and returned an unclosed-directive error.
Correct both readers' source offsets, including parser error positions. Native
regressions verify the complete root range, lexical attribute bytes, acceptance
and the mismatch diagnostic. This is a correction to valid BOM input, not an
expansion of unsupported XML features.

## Remaining boundary

This is a bounded tag-recovery subset, not full libxml diagnostic parity or M1
completion. Attribute/declaration/namespace/entity errors, incomplete lexical
constructs, unsupported XML contexts, filesystem errors and broader environment/
platform acceptance remain open. Live oracle evidence is Linux on pinned PHP
8.5.12/libxml 2.13.9. Portable native tests do not establish live PHP equivalence
on macOS or Windows. All unsupported behavior continues to fail explicitly.
