# Implementation roadmap

Comb is in M1, CLI and configuration. Native linting and fixing are not implemented.
The Phase Zero foundations are established: pinned upstream/runtime, license and
inventory records, oracle tests, differential tooling, CI and an upstream-only
benchmark baseline. This does not establish native compatibility or a speedup.

M1 library slices cover XML discovery/modeling, nested standards and sniff lookup,
installed paths and precedence, supported argument settings, typed properties and
arrays, severity/type/message overrides, message selection, rule exclusions and
raw global/per-rule pattern settings. Pattern compilation and path matching remain
unimplemented. Supported settings now also select positional/file-list targets
and record stdin requests/paths without reading source or stdin content. XML file
defaults now apply conditionally through the same deferred batches.
The native binaries currently expose informational requests and explicit errors
for unsupported analysis. Library capabilities are not complete CLI integration.

## Remaining milestones

| Milestone | Work remaining |
| --- | --- |
| M1: CLI/configuration | Pattern execution, remaining CLI options, stdin content, persistent configuration, complete integration and diagnostics |
| M2: tokenization | Lossless PHP tokens and PHPCS metadata, malformed/version-dependent syntax, other inventoried tokenizers |
| M3: ruleset/engine | Native registry, property validation/default binding, dependencies, file selection, annotations, pattern matching and diagnostic dispatch |
| M4: native sniffs | PSR12 dependency closure first, then every bundled sniff with exact diagnostic and fix parity |
| M5: reports/CLI completion | Machine and human reports, output streams, report files and remaining exit behavior |
| M6: PHPCBF | Transactional edits, conflicts, retokenization, convergence and identical fixed bytes |
| M7: cache/parallel | Invalidation, failure recovery and deterministic output across worker counts |
| M8: distribution | Composer launchers, platform binaries, packaging tests and release provenance |
| M9: ecosystem | Pinned Drupal Coder and further standards, including WordPress, with native dependency closure and corpus parity |
| M10: optional TOML | Parser/converter and XML/TOML equivalence after core parity; XML remains supported |

The first usable linting checkpoint needs configuration resolution, tokenization,
engine dispatch, a small native rule set and diagnostic output. It can precede full
standards and release coverage; unsupported rules must continue to fail explicitly.
Completing configuration alone does not enable linting.

The [compatibility manifest](../compatibility/manifest.json) is the detailed source
of truth. Its parent-feature statuses remain partial until their complete gates
pass; successful focused tests do not complete a whole feature or milestone. No
percentage or delivery date is inferred from fixture counts. See the
[testing plan](testing.md) for future diagnostic/fixer/corpus comparisons and paired
performance gates, including GitHub Actions execution and dedicated-runner timing.
