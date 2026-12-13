# Native persistent configuration command fixtures

The original 26 transactions produced 86 observations across PHPCS and PHPCBF.
The runner places real native binaries in disposable package/bin directories and
unchanged upstream Config.php copies in separate disposable installation roots.
The oracle reads pinned source/tooling through a read-only mount and has one
writable mount containing only its disposable installations, never host executable
aliases. Each PHP child loads its copied Config and runs the pinned Runner so
normal stdout/stderr and exit routing are observed. Nothing analyzes source.

Initial literal data comes from the previously verified codec. Each fresh command
process reads the file left by the prior step. After every step, both sides compare
raw stdout, stderr, exit code and exact CodeSniffer.conf bytes, including absence.
Only the known package root is represented as @CASE@ in observed output; arbitrary
output/content is not normalized. Reviewed expected exit codes are checked before
native comparisons. Prefix preflight admits only reviewed terminal/presentation
options; mutation parameters remain inert data. Copies of Config.php are checked
for changes and unexpected top-level files fail. Raw captures remain ignored.

Cases cover missing/empty/existing files, add/update/delete/show lifecycles,
replacement/reinsertion order, absent deletion without file creation, byte-aligned
and numeric key sorting, quotes/backslashes, Unicode, empty keys/values, flag-like
parameters, missing arguments, ignored suffixes and early exits before mutation.
Native tests additionally verify no-PHP execution, executable/oversized config
rejection without writes, and explicit directory-write failure. Unit/process tests
run on configured platforms; live oracle comparisons are Linux, C locale, closed
stdin. Unprivileged permission errors, concurrent writers, partial write failures,
exhaustive numeric sorting and live macOS/Windows PHP comparisons remain unverified.

Only regular literal files are loaded; read/data/encoding/display limits are 8 MiB.
Writes follow existing filesystem semantics, including symlinks, as upstream does.
Encoding and validation finish before truncating a file. This is not an atomic or
concurrent-write guarantee. No real user/installation config is touched by tests.

Twenty-four additional transactions bring the suite to 50 transactions and 134
observations. They verify stored help/version presentation, CLI override precedence,
PHP string boolean/width conversion, runtime first-wins protection, protected
set/delete behavior with and without an existing file, consumed flag-like values,
missing runtime parameters and early exits. Runtime changes do not restore current
presentation. An unprotected persistent write includes current runtime data, as
the actual Config writer does. No fixture expansion occurred after passing.

Twelve selection-prefix transactions expand the suite to 62 transactions and
158 observations. Standard/report/encoding values can precede help, version or
config commands without triggering analysis, report output or XML loading. Early
exits and runtime/config ordering remain intact. Native standard catalogs come
from actual package/configured roots; this does not claim bundled standards have
been packaged or implemented. Raw Unix configured path entries are preserved;
unrepresentable raw paths fail explicitly on other platforms. Empty installed-path
entries keep PHP's root-marker spelling without enumerating cwd or the root.

Six sniff-selection prefix transactions bring the suite to 68 transactions and
170 observations. Both commands compare complete stdout/stderr, exit codes and
persistent bytes when valid or malformed --sniffs/--exclude precede help, version
or config requests. Cases include protected invalid later values and mixed error
suggestions. No rule loading or filtering occurs. A separate native Unix process
test preserves invalid UTF-8 argument bytes in the diagnostic with PHP unavailable.

Six passive-option transactions bring the suite to 74 transactions and 182
observations. Valid ignore/suffix/annotation prefixes, empty/protected basepaths,
missing basepaths and malformed value syntax precede terminal requests. Complete
stdout/stderr, exit codes and config bytes are compared in both modes. Basepath
preflight admits only the reviewed empty and fixture-relative missing spellings;
other filesystem contexts are outside this command corpus. A native Unix process
regression separately verifies raw invalid-byte basepath diagnostics without PHP.

Five report-destination transactions bring the suite to 79 transactions and 192
observations. Default/named/bare destinations, mixed report assignments and missing
parents precede help/version/config requests. Both command modes compare complete
stdout/stderr, status and persistent bytes without generating reports. Prefix path
preflight admits relative fixture spellings and rejects absolute paths, parent
traversal and special path contexts. A Unix native process test preserves raw
invalid-byte report-path diagnostics with PHP unavailable.

Twenty-five terminal-prefix transactions bring the suite to 104 transactions and
242 observations. Modeled numeric/cache/extension flags, short clusters, existing
and missing targets, file lists, stdin requests, presentation history and runtime
ordering precede terminal actions. Cases verify earlier errors prevent config
writes and help/version ignore later invalid values. Unknown short flags and
complete tokenizer diagnostics retain upstream bytes and exit codes.

The harness now admits reviewed short flags and fixed positional targets. Optional
input_files are confined below inputs/; list lines name only reviewed fixture
paths. Identical inert bytes are created in both installations and checked after
the transaction. Their sources are never scanned/executed. Help aliases can stop
inside a short cluster; prefixes before them are applied before rendering. The
terminal path does not capture constructor stdin or load selected XML. Executable
Execution of INI/bootstrap/filter/generator/interactive/explain contexts remains
unsupported.

Twenty installed-catalog transactions bring the suite to 124 transactions and
282 observations. Explicit installed_catalog cases create identical inert
standard_markers in both disposable installations. The PHP child loads unchanged
copies of pinned Config.php and Standards.php before the upstream autoloader, so
Standards' original dirname-based installation root resolves to that case. Both
source copies and markers are byte-checked; the Standards source hash is recorded
in context. Legacy cases retain their earlier loading boundary.

Marker paths are confined below src/Standards or inputs and end in ruleset.xml.
Installed path values in these cases stay within reviewed inputs roots; short -i
requires this isolated catalog mode. Marker contents are intentionally not XML.
No XML parsing, sniff loading or source analysis is reached. Cases cover zero/one/
many output, Generic child/direct roots, per-root natural order, duplicate names,
Unicode, stored/runtime/bare-relative paths, missing roots and first terminal action
inside clusters. Native tests separately preserve raw name bytes without creating
invalid-byte filenames. No bundled runtime packaging or native rule parity follows
from this metadata display evidence.

Eight generator transactions bring the suite to 132 transactions and 298
observations. They compare canonical/invalid/protected selections before terminal
actions, complete diagnostics, earlier failure before config writes, and ignored
suffixes after version. Optional expected_cbf_codes supplies explicit PHPCBF exits
when they differ from PHPCS; both arrays must match the step count. Existing cases
retain their common expectations. PHPCBF treats this option as unknown; valid
PHPCS selection never reaches generator execution in these terminal probes.

Nine action-flag transactions bring the suite to 141 transactions and 316
observations. They verify a/e prefixes before version/help/config actions, quiet
and repetition, early help inside a cluster, earlier unknown flags, and unknown
long aliases. Both modes compare complete streams/status/config bytes. The oracle
always reaches a reviewed terminal/error path before interactive or explain work.
Standalone native unavailable-action errors are verified by process tests, not
claimed as upstream interactive/explain execution parity.

Eight filter transactions bring the suite to 149 transactions and 332 observations.
They compare named/empty/missing-path selectors before terminal actions, first-value
protection, config display, bare syntax and early exits/errors. No filter is resolved
or run. Separate native process tests assert terminal requests avoid malformed XML
and standalone filtering fails explicitly before constructor input/XML. Those native
unsupported-action errors are not claimed as upstream filter execution parity.

Eight bootstrap transactions bring the suite to 157 transactions and 348
observations. Reviewed comma entries name only existing inert inputs, copied
Config.php, missing.php, the case directory or an empty cwd entry. Terminal/error
paths stop before Runner includes any file. Cases compare appends, empty entries,
missing paths (including after earlier success), bare syntax and early exits. Input
bytes and source copies remain checked unchanged. Native process tests separately
verify a PHP sentinel is never executed and standalone execution fails clearly.
These failures are native unsupported-action boundaries, not PHP include parity.

Thirteen terminal acceptance transactions bring the suite to 170 transactions and
374 observations. Runtime parameters consume flag-like terminal/action/unknown/stdin
values and empty strings; later real actions still win in order. Config set/delete
own flag-like keys, short clusters ignore embedded dashes, earlier unknown flags
stop runtime writes, and missing runtime parameters fail before version. These use
the existing preflight and isolation without broadening permitted execution.
Separate native process tests hold stdin open with malformed XML and no PHP on
PATH, verifying version exits without constructor I/O in both binaries. See
[ADR 0040](../../docs/adr/0040-terminal-acceptance-audit.md).

Nine selected-standard validation transactions bring the suite to 179 transactions
and 392 observations. The optional missing_standard mode requires an isolated
catalog and a reviewed invalid final --standard selection, with restricted prefixes
and fixed inert marker paths. A runtime assignment cannot consume the selection.
The oracle reaches unchanged Runner validation and must exit 16 before XML,
registration or analysis. Cases cover catalog sizes, wrong-extension and missing
paths, first invalid selection, validation before malformed XML, and stored/runtime
installed_paths. Complete streams and config bytes remain compared. Native tests
also preserve raw invalid UTF-8 names; see
[ADR 0041](../../docs/adr/0041-missing-standard-diagnostics.md).

Thirteen document-start XML layouts bring the suite to 192 transactions and 418
observations. The optional xml_error field creates broken.xml in an empty isolated
catalog. Its source is limited to 4 KiB and must contain no '<' byte; the sole
command explicitly selects that file. Thus unchanged Runner/Ruleset reaches
SimpleXML rejection before any XML-driven execution. Guard tests reject executable
or valid XML and unreviewed contexts; the fixture is checked unchanged afterwards.
Both modes compare exact diagnostic paths, line/column, messages, streams, status
and persistent bytes. Coverage includes empty/text/whitespace, LF/CR/CRLF, Unicode,
entity-looking text and UTF-8 BOM combinations. Other malformed XML is outside this
command subset; see [ADR 0042](../../docs/adr/0042-xml-document-start-diagnostics.md).

Twenty-five malformed-tag layouts bring the suite to 217 transactions and 468
observations. xml_error now also admits an exact reviewed tag-error corpus with
no executable directives or references. Other XML, including appended autoload
content, remains rejected by preflight. Existing empty-installation and fixed-argv
requirements are unchanged. Cases compare ordered mismatch and premature-EOF
messages, multiple diagnostics, trailing content, Unicode, BOM, entities, comments,
CDATA and whitespace/newline positions. Source bytes remain checked unchanged.
This does not admit arbitrary malformed XML or claim complete libxml recovery;
see [ADR 0043](../../docs/adr/0043-xml-tag-diagnostics.md).

Forty-six lexical/attribute layouts bring the suite to 263 transactions and 560
observations. xml_error additionally admits an exact reviewed lexical corpus;
initial config, other inputs, executable directives/references and arbitrary or
appended XML remain excluded. Cases cover attribute cascades, entity/numeric
references, truncated tags, comments/CDATA, supported declaration errors and mixed
recovery. Unicode/BOM, repeated CDATA terminators and a later newline verify
positions. Both modes compare complete streams/status/config bytes without source
execution. See [ADR 0044](../../docs/adr/0044-xml-lexical-diagnostics.md).

Two read-only configuration transactions add 22 observations across PHPCS and
PHPCBF, bringing the command corpus to 265 transactions and 582 observations.
They cover show, set, delete, unchanged-value writes, absent-key deletes and
runtime-protected keys. Both processes run under the host UID/GID. Preflight
requires a non-truncating write-open to fail on each disposable read-only config;
a privileged or incompatible filesystem reports a blocker rather than a pass.
The suite compares full streams/status/config bytes and verifies permissions stay
read-only. The native Unix regression also checks exact stderr and unchanged bytes
with PHP absent from PATH; environments that can write the file exercise successful
writes instead. This is Linux permission evidence, not live macOS/Windows PHP
parity. Existing native behavior already matched the oracle, including three
trailing newlines on write errors. No runtime formatting change was needed.

Thirty-five primary dispatch layouts expand the corpus to 300 transactions and
652 observations. Nineteen value-required bare names, ten assignment spellings of
exact switches and two triple-hyphen forms must reject before a later version
request. Four positive controls exercise bare report-width/report-file/empty-name
report selectors and a verbosity cluster. Bare report controls follow the named
report fallback; they are not missing-value errors. The oracle verified all cases
and existing native behavior already matched. The preflight admits only the exact
reviewed rejection spellings, not arbitrary prefixes. A portable native process
regression checks representative exact errors and positive controls without PHP.


Twenty-three qualified XML diagnostic layouts bring the corpus to 323 transactions
and 698 observations. Twenty initial layouts exposed 40 native output mismatches;
three later controls cover Unicode attributes, escaped URIs and explicit xml
bindings. All xml_error inputs remain exact negative-only preflight strings.
The suite compares complete streams/status/config bytes and checks unchanged XML.
Names, namespace scope, aliases, BOM/CRLF columns, duplicate attributes and mixed
recovery are exercised. Warning-bearing or unverified namespace contexts retain
explicit native errors. See [ADR 0046](../../docs/adr/0046-qualified-xml-diagnostics.md).


Nineteen hierarchical namespace URI layouts bring the corpus to 342 transactions
and 736 observations. They verify HTTP/HTTPS authority/path/query/fragment and
percent escapes, user information, IPv6, default namespaces, local rebindings,
schema metadata and Unicode/BOM/CRLF positions. Fifteen initial layouts exposed
30 output mismatches. The exact negative-only URI corpus is admitted by preflight;
appended or arbitrary XML remains excluded. URI syntax is inspected as data only,
with no network lookup or schema fetching. See
[ADR 0046](../../docs/adr/0046-qualified-xml-diagnostics.md#follow-up-absolute-hierarchical-namespace-uris).


Twenty-two malformed attribute layouts bring the corpus to 364 transactions and
780 observations. They cover inherited namespace contexts, plain/qualified missing
values/assignments/whitespace, duplicate-before-fatal ordering, numeric-zero and
entity stopping points, EOF, HTTP scope and Unicode/CRLF names. Initial parity
had 42 mismatches; one layout already matched. Preflight admits exact negative
strings only, including rejection of appended/unreviewed context. See
[ADR 0047](../../docs/adr/0047-xml-attribute-recovery.md).


Twenty-five namespace declaration/EOF layouts bring the corpus to 389 transactions
and 830 observations. They cover valid declarations before later ordinary syntax
failures, local/rebound/default bindings, incomplete qualified opening/closing
names and values, quoted-attribute EOF, duplicates and Unicode/BOM/CRLF positions.
The first 22 layouts exposed 44 mismatches. Three later EOF controls verify an
additional construct error after completed attributes. Exact negative-only
preflight remains in force. See
[ADR 0048](../../docs/adr/0048-namespace-declaration-recovery.md).


Twenty-six expanded-attribute layouts bring the corpus to 415 transactions and
882 observations. They preserve alias warnings alongside fatal errors, raw/alias
ordering, repeated-prefix rescan conditions, URI identity and mixed attribute/
entity/CDATA/tag/EOF failures. The first 22 exposed 40 output mismatches; two URI
controls already matched. Four later controls verify the libxml2 conditional
QName scan. Exact negative-only preflight remains unchanged in principle. See
[ADR 0049](../../docs/adr/0049-expanded-attribute-warnings.md).


Eight warning-isolation include layouts bring the corpus to 423 transactions and
898 observations. Valid parent/intermediate/sibling XML can emit namespace
warnings before a later local included file fails. Only the failing document's
own warnings remain in its error list. Native behavior already matched. Preflight
admits only exact roots plus complete auxiliary XML maps ending in a guaranteed
parse failure; changed/additional files or execution context remain excluded.
Both root and auxiliary bytes are checked unchanged. See
[ADR 0050](../../docs/adr/0050-xml-warning-isolation.md).

Twenty relative namespace URI layouts bring the corpus to 443 transactions and
938 observations. Default namespace warnings precede later fatal errors; relative
prefixed bindings stay quiet. Paths, fragments, queries, escapes, alias identity,
nested/reset/inherited scope, entity/separator/EOF ordering and Unicode/BOM/CRLF
positions are covered. Initial execution exposed 38 mismatches across the 40 new
observations. Preflight admits exact malformed literals only. Valid warning-only
XML and appended/unreviewed sources remain excluded. See
[ADR 0051](../../docs/adr/0051-relative-namespace-diagnostics.md).


Three retained bundled-catalog transactions bring the corpus to 446 transactions
and 944 observations. Exact informational requests verify the six listed standard
names, lowercase selected-name normalization and an additional configured catalog
root. Generic remains available as metadata but excluded from the normal list,
as upstream does. Full retained XML is admitted only before the exact terminal
list action; execution/extra inputs/altered contexts reject. Source bytes remain
unchanged. See [ADR 0052](../../docs/adr/0052-development-standard-catalog.md).


Fourteen deferred missing-reference layouts bring the corpus to 460 transactions
and 972 observations. They retain order/duplicates across nested/repeated includes,
exclusions and mode filters, source spelling/entities/Unicode, and later fatal
XML/file-input priority. Initial 28 observations all mismatched. Exact data-only
root/auxiliary maps guarantee startup failure before extension execution or
analysis; additional files/XML/contexts reject. Other cached-error classes remain
open. See [ADR 0053](../../docs/adr/0053-missing-reference-aggregation.md).


Eighteen four-class cached-error layouts bring the corpus to 478 transactions and
1008 observations. Missing/reserved references, invalid message types and legacy
array properties compose in order, including duplicates, mode flags, multiline
messages and later fatal XML/file-input failures. Initial execution exposed 34
mismatches; the two inactive-control observations already matched. Exact data-only
preflight rejects added files/XML or changed context. See
[ADR 0054](../../docs/adr/0054-cached-configuration-diagnostics.md).


Twelve missing/non-file selected-standard layouts add 24 observations in both
modes, bringing this corpus to 1,032 comparisons. They verify XML-like directory
names, a directory in the ruleset.xml position, wrong/backup suffixes, missing
parents and a regular-file parent. Validation of every selected standard precedes
XML loading, including an earlier deliberately invalid installed marker. Exact
negative-only admission binds each argv to its complete empty-file layout; changed
files, extra XML, execution flags and installed-root changes are rejected. Existing
native behavior already matched. These Linux observations do not verify unreadable
files or macOS/Windows PHP behavior. See the
[retained evidence](../../compatibility/baselines/nonfile-standard-validation.json).


Eleven exact symlink layouts add 22 observations, bringing this suite to 1,054
comparisons. They cover dangling links, physical target extensions, file/directory/
chained aliases, canonical invalid-XML paths, included aliases, non-file ruleset.xml
and validation/terminal ordering. Native behavior already matched. Only reviewed
inert argv/files/link maps are accepted; all regular paths precede links and both
input bytes and link targets are checked afterward. These are Linux CLI comparisons,
not platform-native PHP or general symlink acceptance. See
[the evidence](../../compatibility/baselines/symlink-standard-startup.json).
