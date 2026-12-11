# ADR 0042: XML document-start diagnostics

Status: Accepted

## Context

Ruleset::processRuleset uses libxml errors when SimpleXML rejects a document.
Runner adds short usage and exit 16, routing the message to stderr in both modes.
Native XML parsing already rejected empty documents and invalid leading text,
but exposed a native byte-offset message instead of the upstream message and
line/column. Thirteen document-start layouts produced 26 initial CLI mismatches.

Full libxml error recovery, diagnostic accumulation and wording are broader than
the quick-xml parser's first error. This slice maps only the verified initial
missing-tag class. No C library, PHP invocation or new dependency is introduced.

## Decision

Keep native parser details and original byte offsets. On malformed input, attach
an optional typed diagnostic only when the complete source is valid UTF-8 with
valid XML characters and the first non-whitespace token after an optional UTF-8
BOM is not a tag opener, or the source ends before a tag. Empty source maps to
Document is empty. Other members of this class map to Start tag expected, '<'
not found. A BOM alone belongs to the second class, not the first.

Positions reproduce the pinned initial-whitespace behavior: LF advances the line,
while space, tab and CR advance the column. BOM bytes have no column width. These
positions are distinct from the retained native byte offset and from normalized
XML content. Public Error::phpcs_message returns only mapped errors, preserving
raw path bytes. The CLI supplies platform EOL and the existing short usage wrapper.

Unmapped malformed tags, encoding errors, invalid XML characters, DTDs and other
unsupported syntax retain explicit native failures. Do not label their native
messages as libxml parity or turn unsupported syntax into an accepted document.

## Verification

Actual unchanged Runner/Ruleset processes observe empty input, spaces, plain text,
LF/CR/CRLF combinations, Unicode, an entity-looking string, BOM with text, BOM alone
and BOM with whitespace. Both modes compare complete streams/status/persistent
bytes. The command oracle's optional xml_error mode is bounded to 4 KiB, forbids
any '<' byte and permits only one explicit broken.xml selection in an otherwise
empty isolated installation. SimpleXML must therefore reject before XML-driven
execution. Guard tests reject valid XML, DTD/autoload content, additional arguments,
initial configuration, markers and oversized inputs. Fixture bytes are checked
unchanged after the run.

Native tests cover Unicode and raw invalid-UTF-8 paths, CRLF message presentation,
positions and the absence of mappings for malformed tags and invalid
encoding/characters. The native CLI regression first failed, then passed with PHP
absent from PATH. Compact oracle, initial-failure and final command observations
are retained in compatibility/baselines/config-commands.json.

## Rust API note

Error now retains private optional diagnostic metadata. Existing public fields
remain readable, but external struct-literal construction is no longer possible.
This is a Rust source API break and is identified in the commit and PR. Callers
receive parser errors from parse rather than constructing diagnostic state.

## Remaining boundary

This is document-start diagnostic parity, not complete malformed XML parity or a
completed M1 milestone. Mismatched/unclosed tags, attributes, declaration/entity
errors, multi-error ordering, filesystem failures and broader environment/platform
acceptance remain open. Oracle evidence is Linux with the pinned PHP/libxml build;
portable native tests alone do not establish live PHP equivalence on other systems.
Entity resolution remains disabled and no security policy is changed.
