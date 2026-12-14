# ADR 0065: Connect one compiled rule to shared native CLI startup

Status: Accepted within the integration-first plan, 2026-12-14

## Decision

The normal phpcs binary now accepts a bounded quiet JSON check profile for
explicit PHP/inc files using Generic.Files.LineEndings. XML discovery, selected
roots, nested includes, argument/file defaults, property precedence and deferred
error finalization use the existing shared planner. Do not implement a second XML
resolver inside the engine. PHPCBF remains unavailable.

Represent compiled sniff IDs and physical PHP selections as separate typed
variants. The default generic plan target preserves the filesystem-only library
API, while native startup returns typed selections. Keep raw lexical file identity
for deduplication before canonicalization, and derive property targets lazily to
preserve earlier failure ordering. Existing metadata-only standard directories do
not need invented Sniff.php files.

The first native catalog admits only the canonical exact LineEndings identifier.
Whole bundled standards and categories fail explicitly until every selected rule
and traversal order is implemented. Filesystem lookup remains authoritative;
shadowing/history contexts selecting a physical extension fail at native binding
rather than executing it or guessing its implementation from its basename. This
is an explicit limitation, not complete filesystem/native registry precedence.
Symlinked installations retain the bundled-standard rejection.

Bind the already resolved property table to the implemented schema. Upstream also
retains literal include-reference property entries that are not class IDs. Admit
those inert entries only for includes whose nonempty expansion is entirely the
known native rule; validate the expanded native target. Reject diagnostic
message/severity/type overrides, patterns, other property schemas and physical
PHP selections. Retain every original XML visit for provenance.

Quiet JSON is the first report profile because upstream's normal timing/memory
footer is not yet implemented. Reject unsupported settings rather than dropping
the footer, applying approximate filtering or returning a clean partial report.
Accept up to 1,000 explicit regular files, 8 MiB each, default UTF-8/tab-width/
worker/severity settings and default PHP/inc extension filtering. Check physical
duplicates once. Buffer every analysis before printing aggregate JSON.
Non-ASCII/control-character report paths, other extensions, annotations, files
without PHP open tags, general syntax/maps, stdin, directory discovery, caches,
filters, report destinations, registration restrictions and fixing remain
unsupported. Runtime data other than installed_paths also fails explicitly.
These restrictions are temporary preview limits, not new required configuration.
Native execution never invokes PHP, Docker or extension code and never writes
source, XML, caches or report destinations. No registered sniffs remains an error.

## Evidence

The prior verified binary rejected the explicit native rule as missing with exit
16 and no report. The new native-cli differential suite invokes the actual pinned
PHPCS Runner, rather than constructing a DummyFile. Eight reviewed templates cover
clean/error/mixed-EOL reports, physical duplicates, nested property precedence,
XML file defaults, empty sources and multiple files. Both real commands must match
stdout bytes, empty stderr and exit status after replacing only their isolated
fixture-directory prefixes. Read-only oracle mounts and native file snapshots
check for source mutations. Raw captures and command provenance are retained.

The first comparison caught rejection of inert include-path property metadata;
the corrected binder is covered by the nested-include case. Process tests run
with no PHP on PATH and compare actual Runner snapshots on the native platform
matrix. Later unsupported inputs produce no partial JSON; a physical extension
sentinel is never executed. Existing M1 focused suites remain regression gates.

M1/M2 and complete tokenizer, rule, report, fixer and ecosystem acceptance remain
open. This preview supplies no paired benchmark or speedup claim. Next, implement
the function/call/scope token dependencies still blocking the first upstream
LineEndings fixture, then exercise pinned real-project sources to expose gaps.
