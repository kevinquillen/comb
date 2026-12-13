# ADR 0056: Unreadable persistent configuration and the pinned PHP failure

Status: Accepted, 2026-12-13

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
This is a known mismatch in both modes. The decision below approves the native
failure as a documented deviation, not PHP parity. Oracle source remains unchanged.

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

## Decision

On 2026-12-13 the user approved option 1 and specified that configuration Comb
cannot parse must fail gracefully with a helpful error. Keep the existing
unreadable-config error, empty stdout and exit 16 in both command modes. Do not
imitate the PHP crash, bypass permissions, ignore the config or invoke PHP.
Revisit the comparison when an explicitly approved upstream/runtime pin update
fixes the crash; no pin change is part of this decision.

For malformed or executable literal persistent config, identify the raw file path
alongside the existing parser reason and byte offset. Never echo configuration
contents. Failure precedes informational actions and persistent writes; config
bytes remain unchanged. This does not permit silently skipping XML directives or
waive unrelated XML semantic/diagnostic mismatches.

Native regressions cover actual denied Unix reads for help/version/show/set/delete
in both modes, and malformed/executable data before version/set on all platforms.
The permission regression requires a genuinely unprivileged process and fails
explicitly if the fixture remains readable. It restores fixture permissions after
observation. Windows permission acceptance remains open; the portable malformed
config regression does not establish it.

The historical probe remains unchanged. Current regression/build evidence is in
[graceful-config-failures.json](../../compatibility/baselines/graceful-config-failures.json).
M1-03 and M1 remain incomplete; this decision resolves only the recorded behavior.
