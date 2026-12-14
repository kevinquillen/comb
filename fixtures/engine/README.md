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
supports one input and JSON output with an 8 MiB input cap. Its processing errors
use xtask's exit 1 and stderr; it is not the stable PHPCS CLI contract.

The stable phpcs/phpcbf entry points still reject analysis. Native fixing, full
configuration traversal and broader token mapping remain unimplemented. The pilot
accepts direct LineEndings references and its string eolChar property. Includes,
other XML execution settings, unknown rules and unsupported source contexts fail
explicitly. Original XML bytes and ordered declarations remain available.

`cargo xtask parity --suite line-endings-engine` invokes the actual pinned
DummyFile, real rule, Reporter and default ExitCode calculator. It compares exact
JSON report bytes, metrics and exit codes for supported inputs. This is a
file-level development contract, not Runner/LocalFile/CLI, full rule or ecosystem
parity. The two original LineEndings unit fixtures are retained unchanged as hex,
verified against their pinned paths/hashes and observed through PHP. Their native
close-tag/call/scope dependencies remain explicit mapping blockers, separately
reported and never counted as passing native comparisons. The PHPCS license is
retained in `compatibility/oracle/PHPCS-LICENSE.txt`.

`line-endings-reference.json` retains the initial 14 actual observations for
offline native tests. Complete raw captures remain ignored. Mixed line endings,
default fixable/non-fixable exit bits, Unicode JSON escaping and the single-line
exception have concrete oracle evidence. No performance claim follows.
