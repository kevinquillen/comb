# ADR 0059: Build the first working linting path before M1 closeout

Status: Accepted, 2026-12-13

## Context

Configuration work has accumulated substantial focused evidence, but most recent
slices added edge-case coverage inside M1-03 rather than closing a milestone.
The user correctly questioned whether continued isolated configuration work would
reveal the risks that real tokenization and rule execution expose. Earlier estimates that completion
was close were too optimistic and are not a planning basis.

The user agreed to move toward real tokenization/engine integration and later
exercise pinned Drupal, WordPress, Symfony and Laravel source workloads.

## Decision

Keep M1 open and change implementation order. Start the actual pinned tokenizer
oracle and a lossless native token stream, then wire existing XML resolution into
a minimal serial engine, one dependency-complete native rule and diagnostic output.
Compare complete diagnostics and exit status against PHPCS on real PHP files.
Select the first rule after inspecting its pinned implementation, tests and
dependencies. Do not promise an entire standard or usable ecosystem support from
one working rule.

M1 acceptance requirements and existing regressions remain gates. M2-M5 may now
advance before M1 closeout, with each milestone still requiring its own evidence
before completion. The first integration path must fail explicitly on unsupported
syntax/rules/contexts and must not silently invoke PHP or drop work. PHPCBF stays
unavailable until its required fixing behavior exists.

The tokenizer oracle observes PHPCS's actual PHP tokenizer, including metadata,
not merely PHP token_get_all or a simulated token schema. An oracle-only baseline
does not count as native token parity. Lossless source bytes, positions, code/name
identity, absent-versus-null fields and mapping relationships remain important.

Add pinned real-project source corpora early enough to find integration gaps.
Framework-specific standards, dependency closure and ecosystem parity retain their
M9 requirements. Keep full checkouts disposable/ignored and retain compact
reproducible summaries and licensed fixtures. Never execute project code natively.
Timing claims still require correctness, equivalent settings and provenance.

## Progress reporting

Report separately: working end-to-end behavior, acceptance requirements closed,
remaining implementation, and verification/platform blockers. Test/PR counts are
evidence size, not a completion percentage or delivery forecast. Do not describe
M1 as almost complete while its closeout work remains open.
