# ADR 0041: Selected-standard validation diagnostics

Status: Accepted

## Context

Pinned Runner::init validates every selected standard before loading any ruleset.
The first invalid selection produces exit 16, an error containing the selected
name, a blank line and Standards::prepareInstalledStandardsForDisplay output.
It does not append short usage. Both PHPCS and PHPCBF route this error to stderr.
The catalog uses current runtime installed_paths, not only persistent defaults.

Native startup already returned a typed MissingStandard error before parsing XML,
but the CLI formatted it through a generic Display path. This lost invalid UTF-8
bytes, omitted the catalog and appended short usage. Nine additional command
transactions observed 18 mismatches against the pinned implementation before the
fix. A native process regression also failed on the original output.

## Decision

Recognize this specific startup error in the CLI. Render the selected bytes
without decoding, reuse the installed-standard listing formatter and enumerate
the catalog from initialized runtime data. Preserve exit 16, separate streams,
platform EOL and Runner's lack of usage text. All other error paths retain their
existing behavior. No XML, sniff or PHP execution is added.

The oracle command corpus now permits a narrowly constrained missing_standard
fixture mode. It requires isolated catalogs, one transaction, a reviewed final
invalid standard selection, fixed inert marker paths and restricted prefixes.
Runtime assignments cannot consume the final selection. Unit tests reject consumed
or potentially installed selections. Existing preflight still constrains installed
paths and all other arguments. The actual unchanged Runner stops during validation
before autoload registration or XML parsing, including when the first selected
XML is malformed and a later selection is missing.

## Evidence and limits

The nine layouts cover empty/one/many catalogs, colors, a missing XML path, an
existing file with the wrong extension, first-invalid ordering, validation before
XML, and stored/runtime installed paths. Both command modes compare complete
streams, status and persistent bytes. Native tests additionally preserve invalid
UTF-8 selected-name bytes with no PHP on PATH. Compact baseline, failing and final
records are retained in compatibility/baselines/config-commands.json.

This closes the selected-standard diagnostic mismatch, not every XML/startup error.
Full malformed XML diagnostics, filesystem permissions, special path deviations,
environment behavior and live macOS/Windows oracle equivalence remain open.
Native analysis and registry execution are still unavailable. M1 is incomplete.
