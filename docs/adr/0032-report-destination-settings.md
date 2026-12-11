# ADR 0032: Report destination settings

Status: Accepted

## Context

Pinned PHPCS supports a default report file and per-report destinations. Their
parsing is part of M1, while report implementation and output belong to M5. The
default destination is ignored in PHPCBF before path validation, but named report
options still validate and alter report configuration. Existing Settings APIs
previously modeled report keys with null destinations only.

## Decision

Add a default report_file and retain optional destinations on ordered report keys.
Select the command mode before argv application through Settings::with_mode and
startup::initialize_in_mode. Existing initialize/apply_plan convenience APIs use
Check mode; Fix callers use explicit initialization and apply_plan_from.

Default outputs resolve an existing whole path or an existing parent for a new
file. Named outputs resolve only the parent, preserving the final basename even
for symlinks. Reject directory outputs and missing parents with typed errors that
retain report-name and path bytes. CLI rendering preserves those raw bytes.
Settings only inspect filesystem metadata; no output is opened or written.

The first report assignment replaces defaults. Later named assignments use PHP
array_merge semantics: string keys overwrite in place, integer keys append and
reindex. Plain report= remains first-value protected. Bare report-file and
report-width are named report selections, following the actual branch ordering.
Keep performance timing sticky and preserve XML depth/mode/file-default ordering.

Retain existing 8 MiB argv and 100,000 entry bounds and transactional application.
Special home/archive/fd/NUL path contexts remain explicit native errors when
reached. Ignored Fix-mode default values do not validate or probe those paths.
Executable options remain outside deferred XML admission.

## Evidence

Before implementation, pinned oracle runs passed 708 settings, 398 plan and 192
command observations. Native baselines failed 58, 6 and 10 respectively. Final
focused results and hashes are linked from manifest.m1_report_destinations.
Native tests cover mode-aware startup/XML, first-value protection, merge behavior,
rollback, symlinks, unchanged files and raw invalid-byte process diagnostics.

## Consequences

Report configuration can be inspected without PHP or file-output side effects.
No report class availability, rendering, output writing or end-to-end report parity
is implied. M1 still needs its remaining CLI/config effects and compatibility
audit. Full parity remains explicitly blocked. No benchmark claim is made.
