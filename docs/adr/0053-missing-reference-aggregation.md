# ADR 0053: Deferred missing-reference startup diagnostics

Status: Accepted

## Context

Pinned Ruleset::expandRulesetReference caches missing-reference errors and returns
an empty expansion. It continues through later rules, exclusions and included
documents. MessageCollector preserves their order and duplicates. After
registration, a zero-sniff result adds its own error. Fatal XML or reached file
input failures can interrupt startup before those cached errors are displayed.
Native planning previously returned at the first missing reference.

## Decision

Collect typed missing paths during planning and charge each failed attempt to the
existing cumulative selection-work budget before storing it. Continue normal
traversal and preserve reference order, duplicates, mode predicates and exclusions.
Fatal XML, unsupported operations and resource failures still return immediately.

Keep unfinished selected metadata internal. Public planning APIs finalize cached
errors before returning a successful plan. Their existing singular reference error
is preserved; plural failures retain all paths. The new public MissingReferences
error variant also records selected-path and startup-finalization state. External
exhaustive Error matches must handle the added variant. Startup applies deferred XML
settings before finalization, allowing a reached missing-file error to supersede
the cached reference messages. Failed calls return no partial public plan/runtime.

Render exact full-process error lists only when the final filesystem selection
contains no sniff paths. That permits the reviewed missing-reference-only failure
to append No sniffs were registered without invoking registration or PHP. A
selected filesystem path does not prove a native registration outcome; its cached
errors remain typed and the exact formatter declines that unverified context.
Planning-only errors also decline exact startup rendering, even with no selected
paths, because deferred XML settings have not been applied yet.
This does not add a generic no-rules/analysis fallback.

Retain raw path bytes and use caller platform line endings for cached messages.
Do not execute selected PHP, autoloaders, schemas or analysis. The source pin,
oracle image and dependencies remain unchanged.

## Verification

Fourteen exact local failure layouts add 28 full-process observations across both
modes. They cover single/multiple/duplicate/relative/Unicode/entity references,
nested and repeated includes, exclusions, mode filtering, later fatal XML,
deferred file defaults and an ordinary XML argument. All 28 initially mismatched.
The native no-PHP process regression failed before implementation and now checks
the complete ordered error stream/status and unchanged source/config bytes.

Six planning layouts add twelve observations, including multiple selected roots
and an inert selected sniff path. The oracle retains its exact declared message
count check for every fixture, with an explicit expected count for plural errors;
it compares all messages instead of selecting one. Existing singular fixtures
keep their one-message requirement.

Native tests verify fatal XML priority, unchanged initial runtime, raw Unix bytes,
conservative registration-dependent formatting and the cumulative work boundary.
Oracle preflight admits exact local roots and complete auxiliary maps that always
fail before extension execution or analysis. Altered files, XML and contexts
reject before oracle execution. Compact evidence is retained in
[missing-reference-aggregation.json](../../compatibility/baselines/missing-reference-aggregation.json).

## Remaining work

Other cached configuration error classes and their combinations remain incomplete.
That checkpoint recorded a missing-reference/invalid-type mismatch in both modes,
without waiving it or counting it as passing. The later four-class implementation
and paired regressions in [ADR 0054](0054-cached-configuration-diagnostics.md)
resolve those two observations; the older baseline remains historical. Mixed selected-sniff
registration outcomes and broader startup/filesystem/platform acceptance remain
open. M1-03 and M1 remain partial/incomplete.
