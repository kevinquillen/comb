# Compatibility baselines

All results use PHPCS 4.0.4 at
`bbdc3d0532623e21838b7041a4364383a8126f96` with PHP 8.5.12.
The upstream checkout and fixtures remain unchanged. Phase Zero results below
are upstream-only; the separately scoped M1 comparisons are described first.

## First M1 CLI slice

The following captures are separate from the Phase Zero baselines below and
compare only early informational CLI requests. Other features remain pending.

- `parity-cli-info-1796655833437963202-2713595/`: initial oracle-only validation,
  76 cases verified before native implementation; no native comparison.
- `parity-cli-info-1796655831184544861-2713212/`: fail-closed native stubs differed
  from the oracle in all 76 comparisons. This is the recorded failing baseline.
- `parity-cli-info-1796656164303889132-2730363/`: implementation matched all
  original 76 comparisons with no output, exit-status, or file differences.
- `parity-cli-info-1796656549247277443-2741528/`: expanded suite matched all 86
  comparisons, adding final LF/CRLF, repeated LF, zero, and overflow width cases.
- `parity-cli-info-1796656837356664879-2752667/`: final verification against the
  first-slice native binaries, all 86 comparisons passed with no mismatches.

Each live comparison keeps raw stdout/stderr, process metadata, the isolated XML
fixture, binary hashes, and per-case results. No paths, output bytes, diagnostics,
or timing fields are normalized by this suite. It uses closed stdin and Linux
Docker with fixed locale/terminal settings. Selected portable snapshots are copied
from the oracle-only run; only those screen-output tests adapt PHP_EOL for the
target operating system. No full CLI, analysis, fixer, or speedup claim follows.

`cli-data-*` captures retain help metadata exports from the same oracle. The
embedded asset is checked with `cargo xtask upstream cli-data --check`.

## Second M1 slice: structural ruleset discovery

- `parity-config-discovery-1796658536456557157-2774956/`: all 22 oracle cases
  verified before implementation, with zero native comparisons.
- `parity-config-discovery-1796658560868279841-2775397/`: native stubs produced
  22 mismatches in 22 comparisons, retaining the failing baseline.
- `parity-config-discovery-1796658619627654064-2777681/`: implemented selector
  matched all 22 cases.
- `parity-config-discovery-1796658723689824020-2779275/`: final runner/binary
  verification, 22 comparisons with zero mismatches or fixture mutations.
- `parity-cli-info-1796658747246438090-2780710/`: informational CLI regression
  check after the discovery implementation, all 86 comparisons passed.

The discovery suite observes upstream Config's ordered selected standards and
fixture-relative project paths. The PHP adapter consumes resolved option inputs;
this is not CLI-output, XML-interpretation, persistent-config, or analysis parity.
Raw captures remain unchanged. Context records suite, adapter, and xtask hashes;
the final capture includes the suite JSON used to construct fixture topology.
Snapshots check directory entries, file bytes, and symlink text without following
links. Permission boundaries, network filesystems, and actual Windows/macOS PHP
execution remain unverified. No benchmark was run for either M1 slice.

## Recorded results

- `upstream-tests-1796650243107246963-2666181/`: final upstream test capture,
  including skip details. Primary PHPUnit: 4,184 total, 4,176 passed, 8 skipped,
  0 failures, 24,174 assertions, 824 PHPUnit deprecations. CBF mode: 82 total,
  81 passed, 1 skipped, 0 failures, 157 assertions, 802 PHPUnit deprecations.
  Bash end-to-end: 27 passed, 0 failed/skipped, 40 assertions. All three commands
  returned zero. PHPUnit deprecations are retained under upstream's existing
  test configuration.
- `cli-1796648675171078579-2655856/`: final raw PHPCS/PHPCBF help/version,
  installed standards, default sniffs, persistent and effective defaults, and
  invalid-option behavior. The invalid option returns 16 on both commands.
- `oracle-benchmark-1796650608805290163-2670729/`: final baseline with exact
  corpus coverage and controller source hashes. Three warmups and 15 measured
  samples scan 265 production PHP files totaling 2,303,597 bytes under PSR12,
  one worker, caching disabled, quiet JSON report. Every report contains exactly
  those 265 files, 1,232 errors, 321 warnings, and 1,232 fixable violations.
  Exit status is 3 throughout. These are coding-style violations in upstream's
  source under PSR12, not upstream test failures.

The final benchmark median is 4,010,193,249 ns and nearest-rank p95 is
4,117,637,257 ns. Per-sample timing starts before PHP child creation and ends
after exit and output file close. Docker startup and the development controller
are outside this interval. Machine details, source hashes, raw samples, output
hashes, and the exact invocation are retained in JSON/CSV. The original report
bytes are stored as base64. CPU/process-tree RSS are unavailable. This developer
workstation run supports no native speedup or regression claim.

## Upstream skips

Primary PHPUnit skips two tests requiring bcmath, two requiring PHP below 8.2,
one requiring a different initial short_open_tag setting, and two requiring
Windows. Its SubversionProperties sniff test unconditionally skips because no
SVN metadata is available. The CBF skip also requires bcmath. Exact test names
and reasons are in the final stdout captures. No fixture or assertion was changed
to remove these skips. Coverage outside the primary runtime remains pending.

## Earlier attempts

Raw failed and superseded attempts are retained to explain baseline setup:

- `phase-zero/`: initial Docker sandbox denial and an absolute symlink that did
  not resolve inside the container. These attempts did not run PHPUnit.
- `upstream-tests-1796648367778955981-2648740/`: four Git-dependent assertions
  failed because the copied checkout retained host ownership. The copy procedure
  was corrected without changing upstream source or Git's ownership protection.
- `upstream-tests-1796648482322047081-2652962/`: passing rerun before adding
  detailed skip output.
- `inventory-1796648365884604639-2648297/` and
  `inventory-1796648395682672103-2650900/`: exporter development failures,
  corrected before manifest creation.
- `cli-1796648367208197728-2648604/`: default export failed while the exporter
  was being developed. Other captures completed. Later runs corrected it.
- `cli-1796648396813653402-2651165/`: successful intermediate CLI capture.
- `oracle-benchmark-1796650141654901143-2664935/`: rejected repeated output
  because PHPCS wrote variable timing information to stderr. Quiet JSON output
  was selected explicitly for subsequent benchmark invocations.
- `oracle-benchmark-1796650310701682725-2668116/`: first successful timing run,
  superseded by a run that also asserts exact file coverage and records
  controller source hashes.

Successful inventory captures can be checked against the manifest using
`cargo xtask inventory --check`. A future native case runner must compare both
tools on identical fixture snapshots before any parity or speed claim.
