# Diagnostic and performance testing plan

Comb currently has focused CLI/configuration parity checks. Native diagnostics,
fixing, real-project corpus parity and paired native benchmarks are future gates.
The full parity command reports these missing suites as blockers. The upstream
reference and runtime are pinned in upstream.lock.json; changing that baseline
requires review and a baseline refresh.

## Correctness gates

Compare native output with pinned PHPCS for rule ID, exact message, file, line,
column, severity, error/warning type, fixability, ordering and totals. Check report
schemas and stable bytes, stdout/stderr and exit codes. Cover clean and violating
files, malformed PHP, rule properties, mode flags and configuration precedence.
Only documented fixture roots and genuinely nondeterministic fields may be
normalized. Crashes, timeouts and unknown or unsupported rules are failures.

Run upstream sniff fixtures and boundary cases before full projects. For fixes,
use separate disposable copies, compare final bytes and exit codes, then lint both
results and compare remaining diagnostics. Tests must preserve source line endings
and encoding and prove that the harness detects deliberately introduced mismatches.

## Real projects

Pin exact WordPress and Drupal commits, dependency locks, file lists and rulesets.
WordPress 7.x and Drupal 12 are intended target lines when suitable releases are
selected; these are not currently installed or verified corpora. Start with the
same bundled PSR12 rules on each tool. Drupal Coder and WordPress Coding Standards
need separate pinned dependency closures and native parity before framework-rule
results can be claimed. Bundled PHPCS parity is not ecosystem parity.

Use the same PHP/source compatibility baseline on both sides. An oracle version
change is explicit and reviewed, not an automatic upgrade for a newer corpus.

## Paired measurements

Measure only after correctness passes. Use native release builds and identical
rules, file bytes, worker counts, reports and cache states. Record three warmups
and at least 15 alternating or seeded paired runs; preserve every raw sample,
including failures. Report wall-time median, nearest-rank p95, spread, throughput,
and CPU/process-tree peak memory where comparable. Time child spawn through exit
and output drain. Do not count Docker startup as linter execution time.

Measure direct binaries, Composer launchers and complete pre-commit invocations
separately. Hook tests use staged bytes in disposable Git snapshots without
mutating the real index. Include empty, small and larger staged sets, partial
staging, filenames with spaces/newlines, cold and warm caches and one-file changes.
Use at least 50 paired samples for latency p95. Build/cache restore costs are
reported separately. The 10x target requires equivalent native work, not fallback,
omitted files, stale results or reduced rule coverage.

## GitHub Actions

Current PR Actions run formatting, Clippy, workspace tests, documentation and
focused configuration parity. As native capabilities arrive, correctness suites
will gate PRs; larger pinned corpus/fixer suites will run nightly or on demand.
Upload mismatch details, raw timing samples and provenance as bounded artifacts;
track compact fixtures and reviewed summaries in Git rather than generated trees.

Shared-runner timing is informational. Enforce performance thresholds only on a
dedicated runner with stable hardware and settings, with a confirmation rerun for
regressions. Record exact engine/oracle/corpus commits, dependency locks, ruleset
and executable hashes, runtime/toolchain, OS, CPU, RAM, cache state and workers.
These future corpus and performance workflows are not implemented by the current
configuration work.


## Tokenizer oracle baseline

`cargo xtask parity --suite tokenizer --oracle-only` invokes the unchanged pinned
PHPCS PHP tokenizer for lexical and fully mapped tokens in both command modes.
It preserves binary strings, integer/string keys, all field presence and selected
auxiliary state, with original-content reconstruction checks. Expected API nesting
exceptions remain explicit observations. Unexpected process failures and malformed
captures fail; none is silently skipped. See
[the fixture contract](../fixtures/tokenizer/README.md).

The paired `--suite tokenizer` command remains explicitly blocked until a native
comparator exists. CI's oracle-only step establishes a reference, not native parity
or a full M2 gate. Real file preprocessing, broader PHP syntax and native
engine/diagnostic integration are subsequent work under the approved order.

`cargo xtask tokenize --raw path/to/file.php` inspects the native raw byte lexer
without PHP or Docker. Relative paths use the workspace root; this development
dump limits input to 8 MiB and displays source bytes as hex. Its Mago kind names
are not PHPCS codes. Native tests reconstruct all 22 seed sources and exercise
invalid bytes, truncations, typed errors and source-as-data with empty PATH.
Those are raw-layer checks, not token metadata comparisons or a full M2 gate.

`cargo xtask parity --suite tokenizer-flat` compares every lexical and mapped
token field for 26 explicitly supported flat inputs in both modes, including tab
expansion, UTF-8 fallback, original byte ranges and integer/string code identity.
Auxiliary tokenizer state and general mapping contexts are outside that focused
gate. A compact actual oracle reference runs as native tests without PHP; all 12
unsupported original seeds have explicit rejection regressions. The full paired
tokenizer remains BLOCKED. See [ADR0061](adr/0061-flat-phpcs-token-adaptation.md).

The short-tag regression extends the flat gate to 18 inputs/36 comparisons and
113 retained reference tokens. The earlier 17-input baseline remains historical.
Both live tokenizer and engine gates now verify the observed short_open_tag=1.

`cargo xtask parity --suite line-endings-engine` runs the actual pinned File,
LineEndings rule, Reporter and default exit calculation. It compares exact JSON
bytes, metrics and exit codes for 16 supported sources, including the second unchanged upstream rule fixture.
The first remains captured and verified but explicitly rejected by native mapping;
its rejection is not a passing native comparison. The local developer lint
process test uses empty PATH and verifies findings exit status and unchanged source.
See [fixture details](../fixtures/engine/README.md). Runner/CLI, full rule coverage
and complete tokenizer parity remain unavailable.

Closing-tag and line-comment boundaries extend the flat gate to 26 inputs/52
comparisons and 193 retained tokens. The first failed reference test and exact
upstream fixture promotion are recorded in [ADR0063](adr/0063-php-tag-transition-mapping.md).

`cargo xtask parity --suite line-endings-batch` compares exact ordered multi-file
JSON bytes, per-file metrics and default exit codes for a 100-error batch and a
four-file mixed-result batch. Offline tests use actual PHP report digests; process
tests verify empty PATH, unchanged sources, duplicate/empty input rejection and no
partial JSON on later failure. The generated smoke workload is documented in
[the engine fixtures](../fixtures/engine/README.md); no paired speed claim follows.
