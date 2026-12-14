# ADR 0064: Check the 100-error smoke workload in one native process

Status: Accepted under the user's timing-fixture request, 2026-12-14

## Decision

LineEndings reports once per file, so repeating PHP statements cannot generate
100 errors in one file. Generate 100 LF files under the retained CRLF ruleset and
check them in one process. Keep a 10,000-statement single file for source-volume
experiments. Retain a compact generator/manifest, not 100 tracked fixture copies.

Extend only the development lint command to explicit multiple files. Parse/bind
XML once, process sources serially and render one ordered aggregate JSON report.
Derive totals and default exit bits from complete per-file analyses. Missing or
unsupported later inputs and duplicate labels emit no partial JSON. The helper
accepts 1 through 1,000 explicit files with the existing 8 MiB per-input cap.
Directory discovery, canonicalization and full Runner/CLI behavior remain open.
Stable phpcs/phpcbf analysis is still unavailable.

The public aggregate formatter shares the single-file renderer. It preserves
file/message order, PHP escaping, counts and the platform terminal newline. Empty
lists and duplicate labels fail explicitly. It opens no files and modifies no
source. Native analysis never invokes PHP or Docker.

## Evidence

The verified pre-change debug executable rejected 100 inputs with no report.
The extended release helper produced exactly 100 errors, zero warnings and 100
fixable findings in one process. Independent pinned PHP Reporter captures supplied
byte digests for that batch and a four-file mixed clean/error/warning/empty batch.
Native JSON bytes, metrics and exit bits match. Offline tests retain compact
digests and normalize only the platform report terminal newline. Process tests
use empty PATH, verify unchanged source and reject partial output on later errors.
No registry dependency version changed.

The user reported approximately 2 ms for the tiny release example, 18 ms for the
290 KB large file and 17 ms for 100 files totaling a similar byte volume. These
are single smoke observations, not paired benchmarks or evidence of a speedup.
Equivalent rules/settings/file lists/cache/reports and retained paired samples
remain required before performance claims. No milestone is complete.

Next, return to native catalog/startup integration and remaining token maps.
Readable terminal reports remain M5 work; machine output supports exact comparison.
