# ADR 0056: Unreadable persistent configuration and the pinned PHP failure

Status: Proposed; user decision required

## Observed behavior

An owner-unreadable regular CodeSniffer.conf is tested under Linux UID/GID
1000:1000, with a real failed read-open before native execution. The oracle uses
that same identity, network disabled, pinned PHPCS 4.0.4 and PHP 8.5.12. The config
contains only literal data. Original bytes are verified after observation and
permissions restored in the disposable research directory.

Both phpcs --version and phpcbf --version fail before their terminal action.
Pinned Common::isReadable first tests is_readable, then tries fopen. On failure it
calls fclose(false), which PHP rejects with an uncaught TypeError. The oracle
prints a PHP fatal stack trace and exits 255. Config's intended explicit
unreadable-file error is never reached in these observations.

Existing native Comb instead prints ERROR: Config file <path> is not readable
to stderr and exits 16, with empty stdout. It does not execute PHP or mutate config.
This is a known mismatch in both modes, not a passing permission case or an
approved deviation. Runtime and oracle source remain unchanged.

Raw stream bytes, source/binary digests and identities are retained in
[unreadable-config-probe.json](../../compatibility/baselines/unreadable-config-probe.json).
Only one command per mode was probed; other startup/permission/platform behavior
has no new acceptance claim.

## Options

1. Retain the explicit native unreadable-config error and exit 16, documenting an
   approved deviation from this PHP runtime failure. This provides a useful,
   stable failure without fabricating PHP frames or installation paths. It gives
   up exact output and exit-status equivalence for this case.
2. Reproduce the pinned fatal failure and exit 255. This prioritizes observed
   behavior, including its bug, but requires defining how PHP source locations,
   launcher/probe frames and runtime-specific stack formatting map to a native
   binary. No such mapping or general PHP crash emulation exists today.

Recommendation: option 1, with focused regressions and the deviation retained in
the manifest. No oracle version change, silent fallback or permission bypass is
proposed. This recommendation is pending; it does not itself authorize a waiver
or close M1-03.

## Decision

Pending user review. Repository instructions require stopping for a compatibility
tradeoff. The current explicit native behavior is unchanged while the decision is
pending; the observed mismatch stays visible.
