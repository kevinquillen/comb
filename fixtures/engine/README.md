# First native rule pipeline

Run the development-only native path locally:

```sh
cargo xtask lint --standard fixtures/engine/line-endings-ruleset.xml fixtures/engine/example.php
```

The example deliberately requests CRLF for a file containing LF. It emits the
PHPCS JSON diagnostic `Generic.Files.LineEndings.InvalidEOLChar` and exits 1 for
a fixable finding. It reads XML through the shared ordered model, binds the native
rule directly, tokenizes bytes and reports without PHP, Docker or file mutation.
Paths are relative to the workspace root unless absolute. This development helper
supports 1 through 1,000 explicit inputs and JSON output with an 8 MiB per-input cap. Its processing errors
use xtask's exit 1 and stderr; it is not the stable PHPCS CLI contract.

The normal phpcs preview supports quiet JSON through shared XML startup, including
local includes and XML file defaults. Native fixing, whole bundled standards and
general token mapping remain unimplemented. The development helper accepts direct
LineEndings references and its string eolChar property; includes and other XML
execution settings remain unsupported by that helper's direct binder. Unknown
rules and unsupported source contexts fail explicitly. Original XML bytes and
ordered declarations remain available.

`cargo xtask parity --suite line-endings-engine` invokes the actual pinned
DummyFile, real rule, Reporter and default ExitCode calculator. It compares exact
JSON report bytes, metrics and exit codes for supported inputs. This is a
file-level development contract, not Runner/LocalFile/CLI, full rule or ecosystem
parity. The two original LineEndings unit fixtures are retained unchanged as hex,
verified against their pinned paths/hashes and observed through PHP. Both fixtures
now pass native token and default rule/report comparisons. Full upstream PHPUnit,
File preprocessing and fixing acceptance remain open. The PHPCS license is
retained in `compatibility/oracle/PHPCS-LICENSE.txt`.

`line-endings-reference.json` retains 17 supported actual observations for
offline native tests. Complete raw captures remain ignored. Mixed line endings,
default fixable/non-fixable exit bits, Unicode JSON escaping and the single-line
exception have concrete oracle evidence. No performance claim follows.


## Repeatable timing smoke inputs

Generate or verify the ignored 100-file workload and a larger single file:

```sh
python3 fixtures/engine/generate-smoke.py
cargo build --release --locked -p comb-xtask
time target/release/comb-xtask lint --standard fixtures/engine/line-endings-ruleset.xml .artifacts/line-endings-100-smoke/files/*.php > .artifacts/line-endings-100-smoke/report.json
```

The batch emits exactly 100 errors, zero warnings and 100 fixable findings, with
exit 1. It checks all files in one process, binds XML once and emits JSON after
all inputs succeed. Missing/unsupported later inputs and duplicate names produce
no partial report. These are explicit files; directory discovery and full stable
CLI behavior remain separate work. The generator refuses conflicting files,
symlinks and outputs outside the repository .artifacts tree. Generated PHP files
remain ignored. Optional file/line counts require a fresh output when bytes differ.

The large.php sibling contains 10,000 echo statements and produces one error under
this once-per-file rule. Both default workloads contain roughly 290 KB in total.
These are smoke inputs, not a speedup claim or substitute for equivalent paired
PHP/native corpus benchmarks. Redirecting JSON reduces terminal-rendering noise.

`cargo xtask parity --suite line-endings-batch` compares aggregate report bytes,
per-file metrics and default exit codes with the actual pinned PHP Reporter on
100-file and mixed-result batches. Compact hashes in batch-reference.json support
offline tests; complete captures remain ignored.

## Native phpcs startup preview

```sh
cargo run --bin phpcs -- -q --report=json --standard=fixtures/engine/line-endings-ruleset.xml fixtures/engine/example.php
cargo xtask parity --suite native-cli
```

The native binary now uses shared startup, XML discovery/selection, ordered
includes, property declarations and XML file defaults before binding the one
implemented rule. It emits one buffered JSON report for up to 1,000 explicit
regular PHP/inc files, 8 MiB each. Physical duplicate paths are checked once.
Quiet mode avoids PHPCS's non-deterministic timing/memory footer; other report
profiles remain explicitly unsupported. Native execution does not invoke PHP.

`native-cli.json` contains nine compact source templates. The differential suite
runs the real pinned PHPCS command in a network-disabled read-only container and
the native executable with no PHP on PATH. Only the fixture-directory prefix is
normalized; JSON bytes, ordering, diagnostics, exit codes and empty stderr must
match. It retains raw captures and compares the reviewed reference digest.
Offline process tests compare report content with those actual Runner snapshots
on Linux, macOS and Windows. Real PHP differential coverage remains Linux-only.

The native catalog represents compiled IDs separately from physical PHP files.
Canonical exact LineEndings references are supported. Broader categories/whole
bundled standards, other rules, diagnostic overrides and patterns fail closed.
Physical PHP selections are metadata, never executable native extensions. No
placeholder sniff PHP files are generated. Filesystem lookup currently remains
authoritative, so shadowing/history contexts that select a physical extension
are rejected. Non-ASCII/control report paths, other extensions, files without PHP
open tags, annotations, directory/stdin/filter/cache/fixing and non-default
processing settings remain unsupported. Source and XML files are never modified;
a later unsupported source produces no partial report. No M1/M2 completion,
ecosystem parity or benchmark claim follows from these nine cases.

## Function/call integration

The engine now uses the bounded mapped-token API for simple calls and named
functions with empty parameter lists. Both unchanged LineEndings fixtures pass
the default File/Reporter comparison: 17 cases, zero explicit fixture rejections.
This does not establish full upstream PHPUnit or fixing parity. Parameter and
type syntax, other scopes and auxiliary tokenizer state remain open.
The real native CLI suite now includes a function source: nine comparisons.
See [ADR 0066](../../docs/adr/0066-bounded-function-token-maps.md).
