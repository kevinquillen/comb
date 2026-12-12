# ADR 0048: Completed namespace declarations in XML error recovery

Status: Accepted

## Context

Diagnostic recovery previously parsed attributes independently for lexical errors
and namespace validation. The strict namespace pass could not retain a valid
declaration followed by a malformed ordinary attribute, or handle an incomplete
qualified tag. Twenty-two negative command layouts passed the oracle and exposed
44 native output mismatches across both modes.

## Decision

Have the lexical pass return completed borrowed attributes, the fatal stopping
state and an explicit failed-declaration marker. Namespace preflight consumes
those same records before the diagnostic list is accepted. It can therefore use
valid declarations completed before a later failure, including local/rebound or
default bindings, without inventing declarations after the stopping point.

Recover incomplete qualified opening/closing names through the shared QName
grammar and scope checks. Preserve the observed local-name/QName distinction,
Unicode/BOM/CRLF positions and ordered attribute/EOF cascades. EOF after a completed
quoted attribute emits a construct error before unfinished-tag detail; earlier
duplicates stay between those messages. EOF immediately after a tag name retains
its separate single-message behavior.

Each lexical pass retains at most 100,000 completed attributes. Raw values borrow
the original source; only completed namespace declarations need XML decoding.
Existing cumulative namespace work, source, depth, node and message limits stay
in force. No entity resolver, schema fetch, URI normalization, PHP invocation or
source mutation is introduced. Native parser acceptance is unchanged.

Failed namespace declaration attributes, unknown/reserved/empty bindings,
duplicate declarations and unverified URI forms keep the complete list unmapped.
Expanded-attribute alias warnings now have the scoped handling in ADR 0049. An incomplete or later unread declaration
cannot establish a binding. Matching those warning/recovery paths remains work
under M1-02, not an approved permanent incompatibility.

## Verification

The final 25 negative layouts include current-tag declarations, plain/prefixed/
Unicode roots, local rebinding/default resets, escaped and HTTP URIs, incomplete
opening/closing tags and values, duplicate-before-EOF and Unicode/BOM/CRLF cases.
An intermediate run exposed a remaining two-mode EOF mismatch; three additional
controls cover completed attributes at EOF in plain and namespaced contexts.

Exact negative-only oracle preflight still rejects appended/arbitrary XML and
unreviewed context. Native tests verify exact root/EOF/Unicode detail, no-PHP CLI
streams and unchanged bytes, warning-boundary rejection and the completed-record
resource bound. Compact observations and provenance are in
[namespace-declaration-recovery.json](../../compatibility/baselines/namespace-declaration-recovery.json).

This is scoped Linux oracle evidence. It does not complete namespace/libxml,
platform, ecosystem or M1 acceptance, and does not change the upstream pin or
dependencies.


## Follow-up: expanded-name warnings

Completed records now also support ordered nonfatal alias diagnostics alongside
verified fatal errors. Duplicate classification and warning-only safeguards are
recorded in [ADR 0049](0049-expanded-attribute-warnings.md). Broader namespace
warnings and cross-document aggregation remain open.
