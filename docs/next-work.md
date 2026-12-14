# Next work

Execution order reviewed on 2026-12-13 after PR #72 and the user's approval of
integration-first work. M1 remains incomplete; its existing requirements and
regressions stay in the [exit checklist](m1-exit-checklist.md). See
[ADR0059](adr/0059-integration-first-execution.md) for the sequencing decision.

1. Export the actual pinned PHPCS PHP tokenizer contract, preserving raw bytes,
   token identities, positions and all metadata. Keep oracle-only evidence distinct
   from unavailable native comparisons. The initial 44 observations are retained.
2. Evaluate and implement a lossless native token stream against that oracle.
   Review dependencies/licenses before adoption and reject unsupported inputs
   explicitly while the supported contract grows. The raw byte layer now covers
   the 22 seed sources, and initial PHPCS token fields compare for 18 flat inputs.
   General mapping remains open; the first native rule/development engine path now runs.
3. Connect existing XML configuration to a minimal native registry/serial engine
   and one dependency-complete rule chosen from pinned upstream code and tests.
   The developer LineEndings single/multi-file path is working; catalog/startup
   integration and remaining mapping dependencies are still open.
4. Produce diagnostic output and exit status matching PHPCS for that real PHP path.
   Keep unsupported rules and PHPCBF explicit; the pilot does not establish an
   entire standard, full tokenizer/engine or fixing parity.
5. Add pinned real-project source workloads from Drupal, WordPress, Symfony and
   Laravel as the tokenizer/engine becomes useful. Define exact rules/file lists,
   preserve licenses and retain compact summaries with ignored full checkouts.
6. Use integration findings to prioritize the remaining M1 CLI/XML/filesystem/
   environment gaps and approved-difference regressions. Do not discard the
   remaining requirements or treat a new focused pass as complete M1 acceptance.
7. Implement and run the complete applicable configuration/platform gate, retaining
   unavailable comparators as blockers. Close M1 only when its criteria are met.
8. Expand native rule/dependency coverage toward PSR12, then the rest of core.
9. Run framework-specific standards/dependency and corpus parity under M9; source
   workload testing alone does not establish ecosystem-standard support.
10. Measure paired release-build performance only after correctness, using the
    same workload/settings and retained raw provenance. Packaging remains M8 and
    optional TOML remains M10.

Each item is a work objective, not a promised PR count. Future updates distinguish
working behavior and closed exit requirements from additional coverage and open
implementation/platform blockers. No new runtime capability follows from changing
this queue.
