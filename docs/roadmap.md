# Implementation roadmap

See [generated project status](status.md) for current declared counts and acceptance
item states. Its [maintenance workflow](status-maintenance.md) keeps review and
historical evidence separate from fresh test results.

M1 CLI/configuration remains incomplete. Work now starts toward M2 tokenization
and the first M3-M5 integration path under the user-approved
[integration-first order](adr/0059-integration-first-execution.md). Native linting
and fixing are not implemented.
The Phase Zero foundations are established: pinned upstream/runtime, license and
inventory records, oracle tests, differential tooling, CI and an upstream-only
benchmark baseline. This does not establish native compatibility or a speedup.

M1 library slices cover ordered XML discovery/modeling and traversal, installed
paths/runtime precedence, standard and sniff-reference lookup, properties/arrays,
overrides, exclusions and raw global/per-rule patterns. Supported settings include
positional/file-list targets, Unix nonterminal stdin, presentation/numeric settings,
standard/report/encoding and sniff selections, ignore/basepath/suffix/annotation
values, default/per-report destinations, generator/filter selection, bootstrap paths and interactive/explain requests. These settings
do not implement their later engine, report or fixer effects.

Native binaries support help/version, installed-standard listing (-i), and literal
persistent configuration commands,
with modeled setting/target prefixes applied in upstream order. Compound help
aliases and earlier validation errors are covered by the terminal regression suite.
Startup composes selected XML metadata before its explicit unavailable-analysis
error. Unsupported option contexts and full environment/platform coverage remain
incomplete.

The [M1 audit](m1-audit.md) reconciles every help-inventoried CLI entry, links
existing evidence and lists concrete acceptance gaps. The [M1 exit checklist](m1-exit-checklist.md)
tracks seven required work packages with explicit closure evidence; it does not
waive unresolved behavior or imply seven PRs. M1 is incomplete; 48 partial
CLI entries are bookkeeping for implemented subsets, not passing features.

The tokenizer oracle now captures the actual pinned lexical and mapped APIs.
Its 44 observations include 42 token streams and two expected nesting errors;
no native comparisons are counted. See the
[fixture contract](../fixtures/tokenizer/README.md) and
[retained baseline](../compatibility/baselines/tokenizer-oracle.json). The native
raw lexer reconstructs all 22 seed sources without PHP. Raw Mago kinds and spans
alone do not establish PHPCS token parity. See
[ADR0060](adr/0060-native-raw-lexer.md).

Initial PHPCS adaptation now compares the complete lexical/mapped token fields
for 26 flat inputs in both modes. General maps and auxiliary state parity remain
open, with unsupported contexts rejected explicitly. See
[ADR0061](adr/0061-flat-phpcs-token-adaptation.md). The next integration target is
the first native rule through a serial engine and matching diagnostic output.

That initial development path now binds Generic.Files.LineEndings directly from
the shared XML model and compares JSON bytes, metrics and default exit codes on
16 supported inputs. The second unchanged upstream rule fixture now passes native
token/rule/report comparison; the first remains blocked by function/call/scope maps. The stable CLI and complete
milestone gates remain open. See [the local example](../fixtures/engine/README.md)
and [ADR0062](adr/0062-first-native-rule-pipeline.md). Native catalog resolution,
stable startup dispatch and broader token mapping are the next integration work.

## Remaining milestones

| Milestone | Work remaining |
| --- | --- |
| M1: CLI/configuration | Close M1-01 through M1-07 in the exit checklist, including the complete configuration/platform gate |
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
