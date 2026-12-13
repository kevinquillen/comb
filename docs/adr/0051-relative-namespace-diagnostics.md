# ADR 0051: Relative namespace URI diagnostics

Status: Accepted

## Context

Pinned PHPCS enables internal libxml errors while loading each ruleset. A relative
default namespace declaration produces a warning when its quoted value completes.
If parsing later fails, PHPCS renders that warning before the later fatal errors.
Relative prefixed bindings do not produce this warning because PHPCS does not
enable libxml's pedantic parsing mode. Native parsing already accepted these
bindings, but diagnostic recovery conservatively left their error lists unmapped.

## Decision

Admit a conservative relative-reference grammar in diagnostic recovery. It covers
ordinary and parent-relative paths, absolute paths without a scheme, fragment and
query references, percent escapes and network-path references with a reviewed
nonempty authority. Keep decoded URI identity for namespace comparisons without
normalizing or fetching anything. Invalid escapes, non-ASCII IRIs, empty
authorities, reserved/failed bindings and other unreviewed forms remain unmapped.

Emit default-declaration warnings from the lexical pass immediately after the
closing quote. Emitting them later during namespace resolution would place them
after subsequent lexical errors or require moving the source-position cursor
backward. Prefixed relative declarations remain quiet. Existing message, source,
node, depth and attribute bounds still apply. Warning-only documents do not gain
a fatal diagnostic projection, and XML acceptance is unchanged.

The warning selection follows the reviewed libxml2 2.13.9 xmlParseStartTag2 logic
alongside the existing duplicate-classification translation. Its source hash and
MIT notice remain retained. No registry dependency, PHP/libxml runtime linkage,
oracle image or upstream pin changes.

## Verification

Twenty exact malformed layouts add 40 observations across both command modes.
They cover default and prefixed bindings, alias identity, nesting/reset/inherited
scope, entities before and after declarations, separators, EOF and Unicode/BOM/
CRLF positions. Exact negative-only preflight rejects valid standalone XML,
appended autoload directives and altered execution contexts.

The new native regression failed before implementation. Oracle-only validation
passed, and initial paired execution exposed 38 mismatches; the earlier fatal
attribute case already matched because parsing stopped before its declaration.
Final verification and compact provenance are retained in
[relative-namespace-diagnostics.json](../../compatibility/baselines/relative-namespace-diagnostics.json).
A native process regression checks exact output/status with no PHP on PATH and
unchanged XML. Valid relative namespace controls reach native startup without
executing PHP metadata or resolving schemas.

## Remaining work

Failed declarations, unbound/reserved prefixes, invalid URI diagnostics and broader
encoding/declaration behavior remain open. This finite matrix does not establish
complete XML, platform or ecosystem parity. M1-02 and M1 remain incomplete.
