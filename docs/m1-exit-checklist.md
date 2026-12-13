# M1 exit checklist

Reviewed after PR #48 on 2026-12-12 against PHPCS 4.0.4 at
bbdc3d0532623e21838b7041a4364383a8126f96. M1 is incomplete. This checklist
organizes the existing acceptance gaps; it does not waive requirements, approve
new incompatibilities or mark a feature passing.

The [machine-readable checklist](../compatibility/m1-exit-checklist.json) contains
the item IDs, acceptance requirements, source references, all 49 CLI inventory IDs
and retained evidence provenance. The [compatibility audit](m1-audit.md) retains
the detailed CLI table and historical implementation checkpoints.

## Execution order

M1 remains open while tokenizer and the first serial engine/rule/report path begin.
The user approved this sequencing change on 2026-12-13 to expose integration risks
with real PHP. Existing criteria and regressions remain required for M1 completion;
no item is waived or promoted by starting M2-M5. See
[ADR0059](adr/0059-integration-first-execution.md) and [next work](next-work.md).

## Recorded evidence

The selected checkpoint and its digest are recorded in the machine-readable
checklist and summarized by [project status](status.md). Each checkpoint describes
its own suite scope, counts and source/runtime provenance. Retained observations
are not fresh results merely because the status page was regenerated. Native CI
and Linux PHP comparisons remain different from live macOS/Windows PHP parity.

The INI entry has an approved explicit rejection policy, not a parity pass.
Feature counts and passing fixtures are not completion percentages. Current
counts come from the manifest through the generated page, rather than duplicated
numeric prose here.

For current generated counts and item states, use [project status](status.md).
Follow [the maintenance workflow](status-maintenance.md) after implementation or
fixture changes; CI rejects unreviewed input changes and stale generated output.

## Required closeout work

These seven items are acceptance work packages, not seven PRs. Each requires
linked evidence for its requirements or an explicitly approved boundary decision.
Further failing examples attach to the relevant item. A newly discovered class of
behavior must remain visible and receive a scope review; this checklist is not
permission to discard it or to stop testing after a quota of cases.

| ID | Current state | Required outcome |
| --- | --- | --- |
| M1-01 | Partial CLI/constructor coverage | Map pinned constructor/parser branches to fixtures for all 49 entries in both modes. Close missing configuration paths, including terminal ordering, token ownership, validation, runtime protection and input ordering. |
| M1-02 | Partial XML semantics/diagnostics | Enumerate the supported/rejected XML contract and resolve unapproved mismatches, including qualified names, namespace bindings, declarations/encodings, unknown settings/nesting and ordered CLI errors. |
| M1-03 | Partial filesystem/startup failures | Verify missing/unreadable/non-file paths, inaccessible parents, failed writes, symlinks and installed roots. Preserve exact streams, paths, status, error ordering and unchanged bytes, including error aggregation. |
| M1-04 | Partial environment/platform evidence | Define and execute the applicable stdin/TTY, presentation, locale and path matrix on Linux, macOS and Windows. Record OS-native comparator provenance for platform-specific parity claims. Missing comparators remain blockers. |
| M1-05 | Complete development catalog/layout scope | Retained pinned XML, debug/release listings and named/default/project/configured-root discovery have evidence. Keep filesystem/platform failures and native rule execution under their owning items; release packaging stays M8. |
| M1-06 | Partial compatibility/evidence reconciliation | Reconcile current feature/deviation records and dependencies. Preserve approved INI rejection and security boundaries; do not convert other unimplemented cases into accepted exceptions. |
| M1-07 | Open complete configuration gate | Establish the configuration-wide acceptance matrix/runner, close the other items, and capture final native, differential and platform checks with provenance and no silently skipped failures. |

## Requirements that stay in M1

Parsing and retaining XML directives, references, properties, overrides, patterns
and arguments are M1 work. So are configuration precedence, discovery, immediate
informational/persistent commands and startup diagnostics that can be observed
before native rule execution. Their unresolved behavior cannot be moved to a later
milestone merely because the case is difficult or uncommon.

The remaining XML restrictions are real gaps. In particular, explicit rejection
of a construct that PHPCS accepts is an incompatibility even when it fails safely.
Remaining namespace diagnostics, unsupported bindings, declaration/encoding forms and
unmodeled diagnostics need implementation or an explicit reviewed decision. They
are not automatically covered by the approved INI policy.

The no-native-PHP contract, disabled external entity resolution and explicit
resource failures remain in force. Resource limits and intentional safety
differences must stay documented and visible in results. PHP INI rejection is
recorded in [ADR 0039](adr/0039-php-ini-native-boundary.md); it neither authorizes
silently ignoring an INI directive nor completes M1.

## Execution dependencies stay with their milestones

| Owner | Dependency after configuration modeling |
| --- | --- |
| M2 | Lossless PHP tokens and exact PHPCS token metadata. |
| M3 | Registry, property schemas/class defaults, dependency resolution, file/annotation/pattern execution and serial dispatch. |
| M4 | Native bundled sniffs and their exact diagnostic behavior. |
| M5 | Reports, documentation generators and remaining report/CLI execution effects. Registry-backed explanation also needs M3. |
| M6 | Fixer edits, conflicts, convergence, fixed bytes and write behavior. |
| M7 | Actual cache and worker execution with equivalent deterministic results. |
| M8 | Composer launchers, release archives, signatures and target binary distribution. This does not remove the M1 catalog/layout review. |
| M9 | Ecosystem standards and their pinned dependency closures, including Drupal Coder and WordPress standards. |
| M10 | Optional TOML after core parity; XML remains permanent. |

A modeled selector or property is not proof that its execution works. Keep those
parent manifest features partial until their full behavior is verified. Executable
PHP extensions must continue to fail explicitly in native mode; any future
compatibility mode is separate and cannot count as native correctness or speed.

## Gate meaning and next action

The nine existing focused suites are useful regression gates, but they do not
constitute the missing complete configuration acceptance suite. M1-07 must make
the configuration coverage and its remaining failures reviewable as a whole.
Do not add a successful alias called "M1" that merely runs the same subsets and
then declare the milestone complete.

`cargo xtask parity --suite all` currently exits with an explicit blocker because
complete configuration, tokenizer, sniff, report, fixer, cache, parallel and corpus
suites are missing. That global gate cannot be reported as passing or changed to
ignore missing suites to make M1 appear complete. Configuration closeout must be
reported separately from the later full-project gate.

The final closeout includes formatting, Clippy, workspace tests and doctests,
warnings-denied Rustdoc, inventory/coverage checks and the complete applicable
configuration/platform differential gate. Evidence needs exact commands, pin,
runtime, source/executable hashes, failures, skips and approved differences.

M1-01 now has a [primary dispatch witness map](../compatibility/m1-cli-coverage.json).
Next, extend it through protected-value and validation branches and constructor
default/discovery/input phases before selecting further isolated fixes;
keep M1-02 through M1-04 open while their evidence is incomplete. M1-05's
development catalog contract is complete as recorded above. The next major
technical risk after configuration closeout is M2 tokenization, followed by the
serial engine and a dependency-complete rule subset needed for useful linting.
Real-project and performance work follows the correctness/provenance requirements
in [the testing plan](testing.md). No speedup or usable-linter claim follows from
this audit, and no release pipeline is introduced here.
