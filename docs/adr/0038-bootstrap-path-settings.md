# ADR 0038: Bootstrap path-list metadata

Status: Accepted

## Context

Pinned Config splits every bootstrap= value on commas, resolves each entry without
trimming and appends the resulting paths. Repeated options append again despite
recording override history. Empty entries resolve cwd and directories may pass this
metadata validation. Runner includes files only later. Native execution cannot
invoke PHP or silently run extension code.

## Decision

Store ordered resolved bootstrap paths in Settings, preserving duplicates and
sharing CLI/XML/conditional-default ordering in both command modes. Missing paths
return typed errors retaining raw argument bytes; bare syntax is unknown. Stored
bootstrap keys do not restore paths. Native applications remain transactional,
with existing argv limits and 100,000 cumulative bootstrap paths. Special home,
archive, fd and NUL contexts retain explicit unsupported failures.

Support metadata before early terminal actions, but fail requests requiring native
bootstrap execution explicitly before constructor stdin/XML. XML-derived lists
remain metadata under the unavailable-analysis boundary. Never read source contents,
include PHP or simulate execution. This is not a change to the native no-PHP policy,
and unsupported execution errors are not claimed as upstream include parity.

## Evidence

Add 20 settings layouts, 3 plan layouts and 8 terminal transactions before parsing.
Oracle baselines pass 872/420/348 observations; native initially fails 36/6/12.
Three new settings tests initially fail, then pass. Tests cover ordering, empty and
directory entries, repeated append, no trimming, late cwd, ignored restoration,
XML precedence, missing paths, raw bytes, symlinks, rollback and cumulative bounds.
Native process tests verify no PHP sentinel side effect and explicit blocked execution.

The oracle preflights every path within disposable trees. Settings probes call
actual Config/Ruleset metadata APIs; command probes always terminate before Runner's
include loop. Inert input/source bytes remain checked unchanged. Compact records
are linked from manifest.m1_bootstrap_path_settings. Existing unsupported tests
retain assertions with still-unsupported command/runtime inputs; new bootstrap
validation and execution-boundary tests replace their obsolete classification.

## Consequences

Path metadata is ready for explicit future compatibility design. Native bootstrap
execution stays prohibited, even when paths exist. PHP INI behavior needs an
explicit compatibility decision; complete M1 environment/XML/diagnostic/platform
acceptance remains open. No pin/dependency, benchmark or native linting claim.
