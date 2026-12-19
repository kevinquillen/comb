# ADR 0067: Use unchanged project files to prioritize the next syntax work

Status: Accepted within the integration-first plan, 2026-12-18

## Decision

Establish small fixed-source probes before choosing more synthetic tokenizer
cases. Select two unchanged PHP files from each of Drupal 12.0.0, WordPress 7.0.0,
Symfony v8.2.0 and Laravel v13.0.0. Record release tag objects, peeled commits,
source/license paths, byte lengths and digests. Keep downloaded files ignored and
retain compact provenance and observations. No project checkout, package install
or application execution is required. The PHPCS/PHP/Mago/toolchain pins remain
unchanged.

Use the existing explicit LineEndings CRLF ruleset so the real PHPCS command emits
one fixable error for each original LF file. Compare individual native reports
only when native analysis completes. Record unsupported syntax as a positioned
rejection, never a passing native report or a silently skipped file. Keep the
complete selected file list visible. A mixed batch must return no partial native
report after an unsupported input. This does not test framework-specific standards.

Separate the developer-only network fetch from offline cache verification and
explicit Docker oracle comparison. Bound files to 64 KiB and all selected source/
license resources to 512 KiB. Allow only the four reviewed GitHub repositories
and literal relative paths, fixed commits and expected digests. Preserve source
and license bytes, reject linked cache paths and refuse to overwrite conflicts.
The native executable runs without PHP on PATH; the trusted oracle reads source
as data through the unchanged pinned PHPCS CLI. Neither executes project code.

Collect full-file raw Mago kind counts to expose the surrounding syntax, alongside
the first native blocking token. Raw observations are not PHPCS token-field parity
and do not enumerate every later semantic dependency. Do not infer whole-project
support or performance from the small sample or its silence-file control.

## Observations

The initial verified native binary completed only the tiny WordPress silence
file, matching its actual PHP report. The other seven selected files explicitly
rejected analysis: docblocks in two, namespaces in four and a use statement in
one. The PHP oracle completed all eight files with the expected rule finding.
The repeatable suite preserves this baseline and treats changed observations as
requiring review. It also captures the complete PHP batch while verifying that
native rejection yields exit 16 and no partial JSON.

These first blockers make namespace/import handling and docblock tokenization
concrete next priorities. Complete their token identities, splits, relationships
and boundary behavior against the actual tokenizer before advancing acceptance.
Later class, trait, parameter, type, control-flow and annotation dependencies
remain open even after those prefixes are handled. Do not strip headers or remove
unported syntax from the project files to make native analysis pass.

No native engine behavior or milestone acceptance is changed by this probe slice.
M1/M2, complete rule/PHPUnit/report/fixing and ecosystem gates remain open. Timings
in process-capture metadata are supervision provenance, not benchmark samples or
a speedup claim. Subsequent syntax changes should rerun these unchanged probes
alongside their focused differential tests and explicitly review coverage growth.
