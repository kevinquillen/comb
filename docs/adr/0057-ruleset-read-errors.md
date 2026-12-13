# ADR 0057: Helpful ruleset read failures

Status: Accepted under the user's 2026-12-13 graceful configuration failure policy

## Context

The user approved retaining clear native configuration errors and instructed:
"If we cant parse the config, Comb should fail gracefully, with a helpful error
message." ADR 0056 records the persistent-config case. The same policy applies
when opening or reading selected/included XML fails.

An isolated Linux probe with the host's effective UID/GID and a mode-000 regular
XML file verifies real read denial. Pinned PHPCS 4.0.4/PHP 8.5.12 emits a PHP
file_get_contents warning to stdout, then reports an empty invalid XML document
to stderr. Both command modes exit 16. Earlier native Comb also exits 16 but
reports only a generic included-ruleset I/O error, without identifying its path.
The source bytes remain unchanged.

## Decision

Keep an explicit native failure with empty stdout and exit 16. Identify the
failing canonical XML path and operating-system reason, without printing file
contents, bypassing permissions or invoking PHP. Do not fabricate an empty XML
document or PHP warning. This output difference follows the user's approved
graceful failure instruction and stays visible in the manifest and evidence;
it is not an exact PHPCS diagnostic-parity pass.

Opening/reading XML now returns includes::Error::Read with the canonical PathBuf
and original io::Error. Error::source exposes the underlying cause. Other lookup,
metadata and canonicalization failures retain their existing variants. The CLI
renders raw path bytes directly. The exact PHPCS-message projection does not
claim to format this native deviation.

Adding Read to the public error enum is a breaking API change: downstream
exhaustive matches must handle it, and XML read failures previously wrapped in
Io now use Read. No successful plan, XML semantics, pin, dependency or registry
behavior changes.

## Verification and remaining scope

The new regression initially failed because the native error omitted the path.
Both modes now verify selected and included failures, actual denied read-open,
typed path/cause retention, unchanged permissions/bytes and no PHP on PATH.
The Unix permission test fails explicitly if reads are not denied. This does not
establish Windows ACL or platform-native PHP equivalence.

Compact raw probe streams, before/after observations and current focused-suite
receipts are retained in
[ruleset-read-errors.json](../../compatibility/baselines/ruleset-read-errors.json).
The probe's PHP observations cover selected XML only; included-file native
regressions are not relabeled independent oracle comparisons.

Broader inaccessible-parent, symlink, metadata, write and installed-root failures
remain M1-03 work. This slice does not complete M1-03 or M1 and introduces no
analysis, fallback or benchmark claim.
