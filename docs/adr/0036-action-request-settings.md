# ADR 0036: Interactive and explain request settings

Status: Accepted

## Context

Pinned Config sets interactive=true for -a and explain=true for -e unconditionally,
including when quiet or repeated. Both default false; arbitrary persistent keys
do not restore them. PHPCBF accepts these Config flags, then clears them later
in Runner. PHPCS interactive checking and registry-backed explanation are engine
operations, separate from M1 configuration and early terminal requests.

## Decision

Model two independent booleans in Settings and apply the short flags in shared
CLI/XML/conditional file-default paths. Repeated flags set true even if a caller
changed the public value after a prior application. Quiet does not suppress either
flag. Preserve existing XML mode/depth/sibling and conditional-default behavior.
Do not add long aliases; --interactive and --explain remain unknown.

Allow modeled flags before supported help/version/config actions. Requests for
unfinished native interactive/explain actions fail explicitly with exit 16 before
constructor stdin or XML work. This is a native unsupported-action boundary, not
upstream action-output parity. No terminal loop, registry explanation, PHP execution
or simulated PHPCBF Runner clearing is introduced. Existing transactionality and
100,000-token/8 MiB argv bounds remain in force.

## Evidence

Add 18 settings layouts, 2 plan layouts and 9 terminal transactions first. Oracle
baselines pass 792/408/316 observations; native initially fails 28/4/10. Two new
settings tests initially fail, then pass. Native process tests verify flags before
version avoid malformed XML and unavailable actions fail clearly. Unit tests cover
quiet independence, unconditional repeat assignment and failed-cluster rollback.
Compact records are linked from manifest.m1_action_request_settings.

Oracle observations use actual Config and trusted XML metadata calls, or reviewed
terminal/error commands. They never invoke interactive checking or Ruleset::explain.
Both-mode Config snapshots are distinct from Runner's later clearing in PHPCBF.

## Consequences

Action request metadata is available for future engine/report integration. Native
standalone -a/-e behavior is intentionally unavailable, and no linting/fixing or
full M1 claim follows from parsing these flags. Filter/bootstrap/INI contexts and
the complete environment/XML/diagnostic/platform acceptance audit remain open.
No upstream pin, dependency, benchmark or executable compatibility policy changes.
