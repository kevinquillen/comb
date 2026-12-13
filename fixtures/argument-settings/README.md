# Supported argument settings fixtures

Four hundred thirty-six compact cases run in both PHPCS modes for 872 observations. Each
case applies initial CLI tokens followed by explicit Config calls, or supplies
plain local XML for actual processRuleset integration. Generated files contain
inert bytes; file_lists contains reviewed plain-text input lists, and XML admits
only reviewed args and local includes. No sniff is
registered, loaded or executed, and no cache file is written.

The oracle uses the actual Config constructor and setCommandLineValues with
clean static config data. It reads getSettings directly, preserving symbolic
reportWidth=auto without terminal discovery. It exports only the supported
fields: colors/cache, cache filename, widths, parallel, severities, ordered
extension keys, verbosity, sources/progress/quiet, error recording, local mode
and timing, plus ordered file targets, stdin request state and stdin path.
Extension keys retain integer/string type, order and raw string
bytes through hexadecimal encoding. Only the absolute case root is normalized.

Cases cover first-value protection across calls, initial CLI versus XML batches,
sibling and parent XML precedence, severity's unconditional overwrite, warning
aliases, quiet/progress/verbosity interactions and sticky timing. Numeric cases
include decimal/exponent prefixes, malformed suffixes, whitespace, exact 64-bit
integer boundaries, finite saturation and non-finite exponent conversion. Width
cases distinguish auto, digits, trailing LF, CRLF, signs and whitespace.

Cache cases compare current-directory resolution, existing files, missing
parents, directories, empty values, first-path protection and late batch cwd.
Trailing-dot parent checking remains lexical until the filesystem check; a
missing/.-style path must not be simplified into an existing parent. Extension
cases cover duplicates, empty/zero values, numeric versus string keys and PHP-only
tokenizer suffixes. Invalid tokens/cache paths/tokenizers compare the exact first
diagnostic line and the settings error's process exit code (16).

Input cases cover positional files/directories, duplicates, absolute paths, names
with spaces/dashes, batch cwd, missing targets and the ignored double-dash token.
A lone dash requests stdin, preserving prior files while skipping subsequent file
validation. Lists are still opened in stdin mode, but their entries are skipped.
List lines use LF splitting and PHP default trimming (including NUL/vertical tab,
excluding form feed), and resolve relative to the batch cwd rather than list parent.
Tests cover list ordering, repeated lists, empty lines, dash-named entries and
missing lists/entries. Stdin-path tests cover canonical existing paths, missing
paths, empty/whitespace values and first-value protection. A failed raw resolution
falls back to trimmed text without retrying. XML argument cases verify input-option
depth selection, child cwd, append behavior and protected stdin paths.

XML file-default cases compare actual processRuleset decisions with deferred
native application. Each document checks files after included/excluded documents
finish and before applying its own arguments. If empty, all file text appends after
ordinary arguments in one Config call. File-list arguments in that same call do
not suppress those defaults. CLI/earlier targets do suppress them; empty or
option-only child defaults can leave parent defaults eligible. File mode flags
are ignored as upstream specifies. Raw whitespace, duplicate/empty text, CDATA,
entities, stdin requests and safe option tokens retain argv semantics. Reviewed
unknown options error only when their default token is selected. Local exclusion
XML is preflighted and participates in the same ordering.

Native tests also verify file-token origins, strict-resolver rejection and known
unimplemented operations. Planning rejects executable/traversal/early-exit options
in file text conservatively even if initial CLI files could later suppress them:
the raw planner does not have that CLI state. Passive unknown long options remain
available for conditional Config validation. No unsupported operation executes.
ArgumentBatch.file_defaults is a separate conditional field; it must not be
flattened into ordinary arguments before the eligibility check.

Native and oracle trees are generated separately from the same templates so
@CASE@ inside list contents expands to the correct native/container root. These
are equivalent relocated inputs, not rewrites of user data. Both trees are
fingerprinted before and after execution; only case roots are normalized in output.
Oracle preflight confines every admitted path/list entry to its disposable case.
The original cases supply no stdin bytes and do not test stream consumption,
implicit piped-input detection or source scanning. Native Unix tests separately
cover raw path bytes and symlinks; Windows invalid-byte paths are unsupported.
Symlink tests use valid filenames on every Unix host. When macOS rejects creation
of an invalid-byte filename, tests assert the specific filesystem error, retained
missing-input bytes and raw stdin-path fallback instead of skipping coverage.

Native calls roll back on error. The API bounds each batch to 100,000 tokens,
8 MiB combined argv/list bytes and a cumulative 100,000 target paths. It accepts
regular file lists only; non-regular/list-I/O behavior is an explicit native error,
not claimed PHP warning parity. Native tests cover rollback, resource boundaries,
protected ignored values and rejected home/archive/process-substitution contexts.

Full upstream exception messages, including mode-specific usage text, remain in
raw stdout captures. The original cases do not compare that usage rendering. The sniff-selection
cases below compare the complete diagnostic and mode-specific short usage. The observer rejects executable/interactive/early-exit options,
external XML references and unsafe input/cache paths before actual Config calls. Files
and directory layouts remain inside disposable case roots; snapshots detect file
mutation in both generated trees. The native API returns no partial state on failure and never changes
process cwd or environment. Unix path token bytes are preserved directly; other
platforms require UTF-8 path tokens. Live PHP filesystem parity is Linux-only.

Run cargo xtask parity --suite argument-settings, optionally with --oracle-only,
after pinned oracle setup. Raw captures and generated workspaces stay ignored in
.artifacts/. The suite does not establish persistent Config-file loading,
arbitrary option support, terminal auto-width discovery or native analysis.

Twenty stdin layouts expand the suite to 312 observations across PHPCS and PHPCBF.
For these cases the adapter starts a trusted child running the same probe with
an EOF-terminated regular file on stdin. The real Config constructor reads it
before subsequent batches or XML processing. `stdin_hex` encodes arbitrary bytes;
it is validated before fixture generation. Only these cases add stdinContentHex
to the structural state. The parent retains raw child observations and rejects
nonzero child status, stderr, unexpected counts or identities. All case trees
remain read-only to the oracle; source snippets are data and never executed.

Native observations open the equivalent input file after CLI validation, capture
it through the Unix API, then resume XML/batch application. Cases cover implicit
and explicit input, trim bytes including NUL/VT versus form feed, zero, invalid
UTF-8, CRLF, missing final newline, earlier file preservation, later file skipping,
validation order, stdin path and XML defaults/settings. Separate native Unix socket
tests cover idle readiness timeout, buffered lines, EOF, read errors and limits.
No timing threshold or end-to-end timeout parity is claimed. Interactive terminals,
Windows constructor bypass, delayed PHP writers and Runner's later blocking read
remain outside this evidence. Nonterminal callers must select the capture phase
explicitly; native CLI analysis still fails closed.

Fourteen initial_config layouts verify restoration of modeled settings before CLI
and later batches. The oracle resets static data to reviewed string pairs before
constructing Config; native Settings::restore uses the same pairs. Cases cover
severity/per-type/warning visibility precedence, PHP string booleans, numeric
coercions, width forms, quiet/progress interaction and unprotected restored values
being overridden by CLI or later batches. Those original observations do not export
standard/report/encoding selections; the later selection_state cases cover these fields.

Twenty selection_state layouts add standard/report/encoding observations. Only
these export raw standard/encoding bytes and ordered report key identities.
They use an injected empty standard option to suppress project discovery while
retaining the restored standard list. The original observer's forced PSR12 option
masked two restored-standard cases; correcting that setup exposed their actual
Config values without changing native behavior or weakening comparisons. Earlier
baseline records retain the original adapter hash and are historical, not final
restoration evidence.

Native restore_selection receives the actual pinned installed-name catalog.
Cases verify last nonempty standard selection, no per-entry trimming, empty names,
unknown names, first-report and encoding protection, integer/string report keys,
ASCII encoding folding and sticky performance timing. Those original cases retain
null destinations; later report_state cases below add destination validation. No
file output or rendering is claimed.

Twenty XML selection layouts apply report/encoding through actual processRuleset,
comparing CLI protection (including empty CLI values), unprotected stored defaults,
equal-depth duplicates, parent and sibling depth selection, exclusion visits, mode
filters and missing-value diagnostics. Conditional file defaults cover prior-file
suppression, ignored mode flags and argument-before-file ordering. Child file
defaults can protect a value before parent arguments, even when parent depth
filters the corresponding child arg. Report keys, ASCII encoding folding, raw
Unicode/whitespace and sticky performance timing remain observable. Native planning
rejects executable options; the later destination cases add report path validation. The later standard
cases add catalog refresh; no report loading or source transcoding is implied.

Twenty XML standard layouts exercise actual Config standard assignments after
Ruleset includes. Cases cover bundled/custom names, initial versus XML installed
paths, child/sibling changes, batch cwd for bare roots, mode/depth filtering,
CLI overrides, empty/missing values, file-default suppression and runtime protection.
The adapter admits only installed_paths config/runtime additions, checking every
path before runtime protection or XML processing. Installation-relative dot paths
remain outside this live settings probe; native tests cover them independently.

Native and oracle XML files now expand @CASE@ to their own generated roots, as
file lists already do. Both trees are fingerprinted. These are equivalent original
fixtures, not edits to upstream data. The native observer restores CLI/input state
before planning, passes initial/runtime data into plan_with_runtime, and applies
captured batch contexts through apply_plan_from. Names are metadata only: no
selected standard XML, sniff or PHP code is loaded by the Config setter.

Twenty constructor layouts omit the injected standard option and exercise the real
Config constructor: restored defaults, CLI/runtime token order, current catalogs,
project filename/ancestor precedence, explicit empty standard suppression, stdin
capture after validation/discovery, and continuation into XML with protection intact.
The empty argv case supplies one inert empty token to prevent Config falling back
to the probe script's own argv. Project marker bytes are deliberately inert; no
selected XML is parsed during construction. Tests needing XML continuation invoke
actual processRuleset afterward through the existing safe probe.

Constructor cwd is explicit and confined to each generated tree. Runtime CLI keys
are reviewed and path values are preflighted. Standards that are absolute fixture
paths normalize only their case-root prefix before hexadecimal export; other raw
bytes remain unchanged. Native initialization returns settings and runtime together
through stdin/XML phases. A strengthened continuation layout exposed the observer
rebuilding runtime from loaded defaults; carrying the returned protected state fixed
those two mode differences without weakening assertions. Earlier baseline captures
retain their own fixture hashes; final evidence uses the strengthened layout.

These cases cover the supported constructor subset, not arbitrary CLI options,
interactive stdin, automatic terminal selection, full ruleset construction or native
linting. Native process tests separately verify input validation before the explicit
unavailable-analysis error with PHP absent; the earlier process slice stopped before input capture. Selected-loading process
tests now capture Unix nonterminal input before XML application.

Ten load_selected layouts continue real Config construction and optional captured
stdin through the actual Ruleset constructor, intercepted before registration by
the shared selected-rulesets helper. Native observations call startup::load with
the same initialized settings/runtime. Cases compare multiple/repeated roots,
frozen root queues despite XML standard changes, runtime protection, automatic
project discovery, named roots, document cwd/file defaults, implicit stdin and
missing-standard errors. A successful load is configuration metadata, not a native
sniff-execution result. Report output, full Runner and diagnostic-list rendering
remain unclaimed. Both calling adapter and shared helper hashes are retained.

Thirty-three sniff-selection layouts cover --sniffs/--exclude parsing, PHP falsey
filtering before trim, first-spelling deduplication, first-value protection,
ordered errors and suggested prefixes. The sniff_state observer exports raw code
hex and, for loaded construction, lowercase registration class keys. Error cases
compare complete diagnostic hex including short usage in both command modes.
XML depth, sibling/mode selection, conditional file defaults and CLI protection
use actual Config application. Bare options retain upstream unknown-option errors.

Constructor cases observe the initial CLI restriction/exclusion snapshot before
XML, final cache-dependent clearing and collisions between canonical class keys.
XML-only codes remain visible in settings without changing that initial snapshot.
No listed code is checked for native availability, registered or executed. The
full selected file plan remains intact. Native tests additionally cover raw
invalid UTF-8 diagnostics, rollback and the 100,000-candidate resource limit.

Thirty-one passive_state layouts observe annotations, raw suffix hex, basepath and
ordered ignore-pattern key identities. They compare zero through six backslashes
before commas against the actual pinned PCRE, PHP trimming and integer/string
keys, duplicates, empty/protected values, missing value syntax and ignored literal
config keys. Basepath cases cover existing directories/files, missing paths,
spaces, late batch cwd and null protection. Path probes remain fixture-confined.
XML cases cover depth, mode flags, child cwd, conditional defaults and suppression.

Patterns are stored with upstream's absolute kind; no regex compilation or file
filtering runs. Annotations are not processed, suffixes do not create fixed files,
and basepath is not applied to report rendering. Native tests additionally cover
symlinks, raw invalid bytes, transactionality and split-candidate limits. Complete
basepath diagnostics are compared by config-commands; these settings observations
compare their first line. Special filesystem contexts remain explicit native errors.

Thirty report_state layouts observe the default reportFile and ordered report
key/output pairs. They cover new/existing/missing paths, directories, empty values,
spaces, child cwd, protected defaults and bare report-file/report-width spellings.
PHPCBF ignores default report-file values before validation, while named report
paths validate in both modes. Existing-file resolution differs from parent-only
named output resolution; native Unix tests additionally verify symlink behavior.

Named options replace the first report list, then merge string keys in place and
append/reindex numeric keys with PHP array_merge semantics. Cases cover duplicates,
empty/numeric/case-sensitive names, sticky performance timing and protected plain
report= assignments. XML depth, mode, child cwd and conditional defaults use the
same ordered settings model. Existing selection_state observations still export
keys only; report_state adds destinations explicitly. No report class is loaded,
no output is opened/written, and native availability/rendering is not established.
Native tests separately cover raw invalid-byte CLI diagnostics and mode-aware
startup through XML. Special filesystem contexts remain explicit native errors.

Twenty-four generator_state layouts export the canonical generator setting and
compare complete error diagnostic hex including command-specific short usage.
Cases cover Text/HTML/Markdown, case folding without trim, invalid/empty/list names,
embedded LF/NUL and Unicode, first-value protection across calls, ignored stored
keys, XML depth/siblings/modes, CLI protection and conditional file defaults.
PHPCBF generator syntax is unknown even when the value is a valid PHPCS name.
No generator implementation is loaded or run. Native unit and Unix process tests
separately preserve invalid UTF-8 error bytes; live oracle inputs remain JSON-
representable values. Existing observers keep their earlier field/diagnostic scope.

Eighteen action_state layouts export Config-phase interactive/explain flags. Cases
cover defaults, individual/repeated/clustered flags, quiet behavior, separate calls,
ignored stored keys, unknown long aliases, XML parent/siblings/mode selection and
conditional file defaults. File mode flags retain their existing upstream behavior.
These snapshots precede Runner's PHPCBF clearing and do not invoke an interactive
loop or registry explanation. Native tests separately verify unconditional repeat
assignment, rollback, terminal requests and explicit unavailable-action failures.

Twenty filter_state layouts export optional filterHex, distinguishing null from an
accepted empty string. They cover names, missing custom paths, casing/whitespace,
zero, embedded LF/NUL/Unicode, first-value protection across calls, ignored stored
keys, bare syntax, XML depth/modes, CLI protection and conditional defaults.
Selectors remain opaque; no class or path lookup runs. Native unit tests additionally
preserve invalid UTF-8 bytes and verify failed batches roll back.

Twenty bootstrap_state layouts export normalized canonical bootstrapPaths. Cases
cover ordered/duplicate/repeated appends, empty entries, directories, missing paths,
no trimming, names with spaces, late/child cwd, ignored stored keys, bare syntax,
XML depth/modes and conditional defaults. Every comma entry is preflighted within
the disposable case, including ignored/suppressed values. Sources remain inert;
only Config/Ruleset metadata code runs, never Runner's include loop. Native tests
separately cover symlinks, raw missing-path bytes, rollback and cumulative limits.
Live path cases use JSON-representable filenames; special home/archive/fd/NUL
contexts retain explicit native unsupported boundaries.

Forty-two isolated constructor cases cover the fourteen persisted defaults read by
Config::restoreDefaults, each with empty, zero and nonempty strings. Both command
modes add 84 observations, bringing this suite to 956. The reviewed key/value
index is compatibility/constructor-defaults.json. Cross-setting and CLI/XML
protection combinations remain separate coverage work.

Forty-two override layouts exercise all fourteen persisted defaults with CLI
overrides, late Config batches and actual XML arguments. Both modes add 84
matching observations, bringing argument-settings to 1,040 comparisons. Severity
and standard assignments retain their distinct overwrite behavior, while ordinary
protected settings retain the earlier CLI value. Quiet/progress and warning
controls keep their upstream interactions.

Twelve constructor composition layouts add 24 matching observations, bringing
argument-settings to 1,064. They combine project discovery, explicit standards,
file lists, invalid targets, explicit stdin, implicit stdin and whitespace-only
input. Missing list files still fail after stdin is selected; missing entries
inside a readable list are skipped when stdin was selected earlier. Live terminal
and delayed-input/platform behavior remain open.


Four catalog acceptance layouts add eight observations, bringing this suite to
1072. Actual selected XML verifies configured external defaults, named selection,
project precedence and explicit-over-project selection through effective parallel
settings and raw standard selections in both modes. Existing implementation
already matched; no native mismatch was invented. See
[ADR 0055](../../docs/adr/0055-development-catalog-acceptance.md).
