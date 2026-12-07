# Informational CLI fixtures

These cases target early informational exits and unknown-option errors in the
pinned PHPCS/PHPCBF 4.0.4 commands. They do not exercise analysis or fixing.

`cases.json` supplies the same arguments to both modes and records the expected
upstream exit code. Live comparisons retain output bytes without normalization.
The project XML intentionally references an unavailable standard: successful
help/version requests must exit before attempting to resolve it.

Selected `snapshots/` outputs are copied unchanged from verified oracle-only
captures. Their source and revision are recorded in `snapshots/provenance.json`.
Portable Rust tests adapt only PHP_EOL when comparing those Linux screen
captures on Windows. The live Docker suite remains Linux-only.

The upstream BSD-3-Clause notice and translated-source attribution are preserved
in `compatibility/oracle/PHPCS-LICENSE.txt` and `THIRD_PARTY_NOTICES.md`.

Full live-run captures go to ignored `.artifacts/` and CI artifacts. Keep only
the selected snapshots, case definitions, and reviewed result summaries in Git.
Snapshot provenance points to the compact historical summary.
