# ADR 0031: Passive analysis settings

Status: Accepted

## Context

M1 must preserve upstream configuration before the analysis engine exists.
Pinned PHPCS 4.0.4 accepts ignore patterns, basepath, fixed-file suffixes and an
annotation disable flag. Parsing these values does not establish their later
engine, reporting or fixer effects. Literal persistent config keys do not restore
these four settings through Config::restoreDefaults.

## Decision

Store annotation enablement, raw suffix bytes, optional basepath and ordered ignore
keys in Settings. Every ignore entry has upstream's absolute pattern kind. Reuse
PHP integer/string key identity and trim behavior without compiling expressions.
Implement the actual PCRE splitting rule: a comma splits after zero or exactly two
backslashes. Runs of three or more do not split, even when the run length is even.
This follows executable upstream behavior rather than interpreting its comment as
a general odd/even escaping rule. Backslashes are retained in pattern bytes.

Basepath resolves against the reached Config call's cwd and must name a directory;
empty input produces null. Prefer the resolved path, retaining raw fallback bytes
when resolution fails. Native special-path restrictions remain fail-closed. Errors
are typed, and CLI rendering preserves raw basepath diagnostic bytes. Each reached
setting protects later values, including empty values. Settings application remains
transactional, bounded by existing argv limits and 100,000 split ignore candidates.

Admit these settings through reviewed XML arguments, conditional file defaults and
informational/config prefixes. Preserve existing depth, mode and call ordering.
Keep executable options outside this admission. Tests for unsupported XML options
now use filter; new differential cases cover the newly admitted settings.

## Evidence

The pinned oracle passed 648 settings, 392 plan and 182 command observations before
implementation. Native baselines failed 58, 6 and 8 respectively. Compact baseline
and final provenance records are linked from manifest.m1_passive_analysis_settings.
Native tests cover malformed bytes, symlinks, rollback, protection and boundaries.
No upstream source or fixtures were changed, and the pin/dependencies are unchanged.

## Consequences

Configuration can be modeled without invoking PHP. No ignore pattern matching,
annotation processing, report path stripping or fixed-file output is implemented
by this slice. Remaining CLI/config effects, report destinations and the final M1
audit remain open. Full parity stays explicitly blocked; no benchmark claim is made.
