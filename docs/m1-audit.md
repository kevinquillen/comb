# M1 compatibility audit

This audit follows PR #32 against PHPCS 4.0.4 at
bbdc3d0532623e21838b7041a4364383a8126f96. M1 remains incomplete. It reconciles
implementation and test references for all 49 help-inventoried CLI entries; it
does not add runtime behavior or establish complete CLI compatibility.

For current closeout requirements, use the [M1 exit checklist](m1-exit-checklist.md).
It consolidates the remaining work after PR #48 without changing compatibility
requirements or feature pass status. The implementation notes below retain their
original checkpoints; their observation counts are not cumulative current results.

The manifest previously left 44 entries unstarted, despite settings and persistent
command slices already having landed. After linking successful retained witnesses,
42 entries were partial and 7 remained unstarted at that checkpoint. Native -i
listing brought the count to 43 partial and 6 unstarted. Generator selection now
brought it to 44 partial and 5 unstarted. Interactive/explain request metadata now
brought it to 46 partial and 3 unstarted. Filter selection now brings it to
47 partial and 2 unstarted. Bootstrap path configuration now brings it to
48 partial and 1 unstarted. None is
passing. The original bookkeeping
change does not increase runtime coverage or introduce a compatibility percentage.

## What exists

The native library models ordered XML and includes, sniff/reference lookup,
installed-path/runtime precedence, properties/arrays, overrides/exclusions and raw
patterns. Supported settings cover input targets/lists, Unix nonterminal stdin,
presentation, numeric values, standard/report/encoding selection, sniff selections,
ignore/basepath/suffix/annotation values and report destinations. Settings inspect
paths without executing source, PHP sniffs or report implementations.

Native command processes support help/version and literal persistent configuration
commands, plus a reviewed subset of configuration prefixes. Startup can discover
and traverse selected XML with shared ordering. Its final analysis action still
fails explicitly. Library setting support does not mean every prefix is integrated
with every early-exit command, or that its analysis/report/fixer effects exist.

## CLI inventory reconciliation

Each row corresponds to one existing manifest feature. Partial means the linked
subset has implementation and focused evidence. Exact fixture witnesses and
implementation paths are in compatibility/manifest.json; unstarted entries retain
explicit reasons. The help inventory describes targets as entries too: `<file>`
is positional syntax, and the INI entry is spelled `-d`, not a native long option.

| Inventory entry | Current coverage | Remaining boundary |
| --- | --- | --- |
| `-` | settings subset | Terminal-prefix integration and downstream effects |
| `-a` | settings/terminal subset | Interactive checking engine and terminal behavior |
| `--basepath=<basepath>` | settings subset | Terminal-prefix integration and downstream effects |
| `--bootstrap=<bootstrap>` | settings/terminal subset | PHP execution prohibited natively; explicit compatibility policy remains separate |
| `--cache[=<cacheFile>]` | settings subset | Terminal-prefix integration and downstream effects |
| `--colors` | informational/presentation subset | Complete prefix ordering and environment/platform audit |
| `--config-delete <key>` | native command subset | Complete prefix ordering and error/platform audit |
| `--config-set <key> <value>` | native command subset | Complete prefix ordering and error/platform audit |
| `--config-show` | native command subset | Complete prefix ordering and error/platform audit |
| `-e` | settings/terminal subset | Registry-backed explain execution |
| `--encoding=<encoding>` | settings subset | Terminal-prefix integration and downstream effects |
| `--error-severity=<severity>` | settings subset | Terminal-prefix integration and downstream effects |
| `--exclude=<sniffs>` | settings subset | Terminal-prefix integration and downstream effects |
| `--extensions=<extensions>` | settings subset | Terminal-prefix integration and downstream effects |
| `<file\|directory>` | settings subset | Terminal-prefix integration and downstream effects |
| `--file-list=<fileList>` | settings subset | Terminal-prefix integration and downstream effects |
| `--filter=<filter>` | settings/terminal subset | Filter class/path resolution and execution |
| `--generator=<generator>` | settings/terminal subset | Documentation generation and M5 output |
| `-h, -?, --help` | informational/presentation subset | Complete prefix ordering and environment/platform audit |
| `-i` | native command subset | Runtime XML packaging and full filesystem/platform audit |
| `--ignore=<patterns>` | settings subset | Terminal-prefix integration and downstream effects |
| `--ignore-annotations` | settings subset | Terminal-prefix integration and downstream effects |
| `-l` | settings subset | Terminal-prefix integration and downstream effects |
| `-m` | settings subset | Terminal-prefix integration and downstream effects |
| `-n` | settings subset | Terminal-prefix integration and downstream effects |
| `--no-cache` | settings subset | Terminal-prefix integration and downstream effects |
| `--no-colors` | informational/presentation subset | Complete prefix ordering and environment/platform audit |
| `-p` | settings subset | Terminal-prefix integration and downstream effects |
| `--parallel=<processes>` | settings subset | Terminal-prefix integration and downstream effects |
| `-d <key[=value]>` | unsupported | Explicit PHP runtime compatibility decision |
| `-q` | settings subset | Terminal-prefix integration and downstream effects |
| `--report=<report(s)>` | settings subset | Terminal-prefix integration and downstream effects |
| `--report-file=<reportFile>` | settings subset | Terminal-prefix integration and downstream effects |
| `--report-<report>=<reportFile>` | settings subset | Terminal-prefix integration and downstream effects |
| `--report-width=<reportWidth>` | informational/presentation subset | Complete prefix ordering and environment/platform audit |
| `--runtime-set <key> <value>` | settings subset | Terminal-prefix integration and downstream effects |
| `-s` | settings subset | Terminal-prefix integration and downstream effects |
| `--severity=<severity>` | settings subset | Terminal-prefix integration and downstream effects |
| `--sniffs=<sniffs>` | settings subset | Terminal-prefix integration and downstream effects |
| `--standard=<standard>` | settings subset | Terminal-prefix integration and downstream effects |
| `--stdin-path=<stdinPath>` | settings subset | Terminal-prefix integration and downstream effects |
| `--suffix=<suffix>` | settings subset | Terminal-prefix integration and downstream effects |
| `--tab-width=<tabWidth>` | settings subset | Terminal-prefix integration and downstream effects |
| `-v` | settings subset | Terminal-prefix integration and downstream effects |
| `--version` | informational/presentation subset | Complete prefix ordering and environment/platform audit |
| `-vv` | settings subset | Terminal-prefix integration and downstream effects |
| `-vvv` | settings subset | Terminal-prefix integration and downstream effects |
| `-w` | settings subset | Terminal-prefix integration and downstream effects |
| `--warning-severity=<severity>` | settings subset | Terminal-prefix integration and downstream effects |

The inventory groups help aliases under `-h`; pinned Config also accepts `-?` and
`--help`. Bare `--` is ignored rather than switching to an end-of-options mode.
Named report syntax is represented by the generic report entry; bare
`--report-file` and `--report-width` are named selections in upstream branch order.
Those aliases/edge spellings do not add inventory features or passing claims.

## Terminal-prefix mismatch and resolution

For `phpcs --parallel=2 --version`, the pinned upstream returns its version with
exit 0, while the current native process returns an unsupported-option diagnostic
with exit 16 in the retained audit baseline. Terminal-prefix integration now
applies modeled settings and targets before reached help/version/config actions.
The expanded command suite covers the original parallel mismatch, short clusters,
validation order, file lists and stdin requests. Its new prefix cases match the
pinned oracle in both command modes. See [ADR 0033](adr/0033-terminal-prefix-settings.md)
for the implementation boundary and retained failing/final evidence.

The original audit mismatch remains historical evidence, not a current failing
claim. Unimplemented executable contexts and full environment/platform behavior
remain outside the new focused guarantees.

The read-only probe is retained in
[the audit baseline](../compatibility/baselines/m1-audit.json), including exit codes,
combined terminal captures and source/binary/lock hashes. It uses the pinned
network-disabled oracle image and never starts analysis. Unlike the normal
command suite, this manual probe does not separate stdout and stderr, and it
makes no stream-level parity claim. It is excluded from successful suite counts.

## Remaining acceptance work

The [current numbered exit checklist](m1-exit-checklist.md) tracks seven work
packages: CLI/constructor coverage, XML semantics/diagnostics, filesystem/startup
failures, environment/platform behavior, development standard layout, compatibility
reconciliation and the complete configuration gate. Its
[machine-readable record](../compatibility/m1-exit-checklist.json) contains explicit
acceptance requirements and source references. These are work packages, not a PR
estimate or permission to waive remaining edge cases.

The user-approved INI limitation remains separate from unapproved incompatibilities.
Native execution dependencies keep their existing milestone owners; configuration
input and startup errors remain M1 requirements. Parent features stay partial until
their whole behavior passes, and the global all-suite blocker remains visible.

## Evidence and validation boundaries

The retained final settings run has 708 matching observations; the command run has
192. Newly linked witnesses were checked against successful actual observations,
not inferred solely from fixture names or Rust coverage. Existing informational
references remain intact. These runs predate this documentation audit and are
reused evidence, not newly executed tests. The prior nine focused suites totaled
1,701 matching observations; they did not cover the original prefix mismatch.
The later terminal-prefix slice expands this to 1,751 matching focused observations,
including the regression. These are separate checkpoints, not one combined run.

Tokenization, registry/listeners, rule binding, annotation/pattern execution and
native diagnostics remain M2-M4. Report rendering/writing and fixer effects remain
M5-M6. Cache/parallel execution, distribution and ecosystem gates follow their own
milestones. Optional TOML remains M10. No benchmark or speedup is claimed.

## Installed-standard display follow-up

Native PHPCS and PHPCBF now implement -i against actual package/configured catalog
metadata. Empty, single and multiple catalogs, Generic handling, natural per-root
order, duplicates, runtime paths and clustered terminal actions have focused
command evidence. See [ADR 0034](adr/0034-installed-standards-command.md). The latest
nine focused suites total 1,791 matching observations; complete M1 remains open.
Listing a standard does not establish executable native rules or bundle its XML.

## Generator selection follow-up

Generator-option parsing, canonical names, protection, XML/file-default precedence
and full diagnostics now have focused evidence. PHPCBF treats generator options as
unknown; it does not select a generator. See
[ADR 0035](adr/0035-generator-selection-settings.md). Generator classes/output remain
M5 work. The latest nine focused suites total 1,861 matching observations; M1 is
still incomplete.

## Interactive/explain metadata follow-up

Config-phase -a/-e requests now have focused CLI/XML/file-default evidence in both
modes. They set flags independently of quiet and can precede supported terminal
actions. Native interactive checking and registry-backed explanation remain explicit
failures; PHPCBF's later Runner clearing is separate from these Config snapshots.
See [ADR 0036](adr/0036-action-request-settings.md). The latest nine focused suites
total 1,919 matching observations. M1 remains incomplete.

## Filter selection follow-up

Raw filter selector metadata and first-value protection now have focused CLI/XML
and conditional-default evidence in both modes. No selector is validated, resolved
or executed by this parsing. Native requests requiring filtering remain explicit
failures. See [ADR 0037](adr/0037-filter-selection-settings.md). The latest nine
focused suites total 1,981 matching observations; M1 remains incomplete.

## Bootstrap path follow-up

Bootstrap path validation, append ordering and CLI/XML/conditional defaults now
have focused metadata evidence in both modes. Native execution remains prohibited;
terminal commands never include files. See [ADR 0038](adr/0038-bootstrap-path-settings.md).
The latest nine focused suites total 2,043 matching observations. PHP INI parity
and the complete M1 acceptance audit remain open; one unstarted CLI entry does not
make the other partial entries complete.

## PHP INI compatibility decision

The user selected explicit native rejection on 2026-12-11. Both `-d` and XML
`<ini>` remain unsupported, including directives ignored by PHP. Seven pinned
Config probes and two known native mismatches are retained in
[the compact evidence](../compatibility/baselines/php-ini-policy.json). These are
not passing parity cases. The decision closes the policy question, while the
compatibility gap and remaining M1 acceptance gates stay open.

## Terminal parameter ownership and constructor I/O follow-up

Thirteen additional transactions exercise flag-like runtime/config parameters,
empty values, stdin markers, short-cluster dashes and first terminal/error ordering.
The command corpus now has 170 transactions and 374 observations across both modes.
Native process tests also keep stdin open with malformed project XML present,
requiring exact version output and no writes while PHP is absent from PATH.
See [ADR 0040](adr/0040-terminal-acceptance-audit.md). This is a focused acceptance
subset; complete environment, XML errors and platform acceptance remain open.

## Missing selected-standard diagnostics follow-up

Native startup now matches Runner's selected-standard failure: exit 16, raw selected
name and current installed-standard catalog on stderr, with no short usage. Nine
new transactions cover this before any selected XML is parsed, including catalogs
from stored/runtime paths. The command suite now has 392 observations. The retained
initial baseline had 18 mismatches; this slice fixes that concrete gap. See
[ADR 0041](adr/0041-missing-standard-diagnostics.md). Malformed XML diagnostics,
permission failures and the broader environment/platform audit remain open.

## XML document-start diagnostics follow-up

Empty documents and invalid initial text now have focused libxml message and
line/column mappings in native CLI output. Thirteen new layouts add 26 observations
in both modes; the full command corpus now contains 418 observations. Native parser
byte offsets remain available, and unmapped errors still fail explicitly. See
[ADR 0042](adr/0042-xml-document-start-diagnostics.md). Mismatched/unclosed tags,
attribute/declaration/entity diagnostics and multi-error recovery are still open;
this does not complete the malformed XML gate or M1.

## Ordered XML tag diagnostics follow-up

The native CLI now has an ordered diagnostic list for a verified subset of complete
XML tag tokens: mismatches, premature EOF and content after the root. Twenty-five
layouts resolve 50 initial mismatches; the full command corpus has 468 observations.
Malformed input still rejects and native details remain available. The associated
source-offset correction also fixes valid BOM rulesets with empty child tags. See
[ADR 0043](adr/0043-xml-tag-diagnostics.md). Declaration/namespace/attribute/entity
errors, incomplete lexical constructs, filesystem errors and environment/platform
acceptance are still open. Full malformed XML parity and M1 remain incomplete.

## XML lexical and attribute diagnostics follow-up

The native mapper now preserves the reviewed attribute cascades, entity/reference
errors, truncated tag/comment/CDATA detail and supported declaration diagnostics.
Forty-six layouts expand the command corpus to 560 observations. A first 44-layout
baseline had 88 mismatches; later CDATA probes verify the column bias and LF reset.
See [ADR 0044](adr/0044-xml-lexical-diagnostics.md). Namespaces, alternate encodings/
versions and remaining unverified grammar retain explicit native failures. Full
XML error parity, filesystem/startup and environment/platform acceptance remain
open; M1 is incomplete.

## XML namespace metadata follow-up

Valid namespace declarations and bound qualified attributes now remain ordered,
source-aware metadata. Thirteen model layouts and three planning layouts address
26 and six initial mismatches respectively. Prefix scopes, defaults/resets and
schema aliases are supported without schema/PHP execution. See
[ADR 0045](adr/0045-xml-namespace-metadata.md). Bound qualified elements now have the metadata behavior documented below.
Unsupported bindings and full namespace diagnostic recovery still fail explicitly; M1 remains
incomplete, including filesystem/startup and platform/environment acceptance.

## Read-only persistent configuration acceptance

Two additional transactions add 22 matching observations, bringing the focused
config command corpus to 582. Existing native behavior preserves the pinned
read-only write diagnostic, including three trailing newlines, exit 16 and
unchanged file bytes. Runtime-protected keys avoid writes; absent-key deletion and
show still succeed. A native Unix regression checks exact stderr with PHP absent.
The oracle now runs with the host UID/GID, and preflight blocks environments where
the read-only fixture can still be opened for writing. Full streams, config bytes
and retained read-only permissions are checked. See the compact evidence in
[config-permission-acceptance.json](../compatibility/baselines/config-permission-acceptance.json).

No native runtime change was required. Unreadable configs, inaccessible parents,
other write failures, ACLs, race conditions, network filesystems and live
macOS/Windows oracle acceptance remain unverified. This closes this narrow
acceptance subset only; M1 and the all-suite parity gate remain incomplete.

## Opaque xsi namespace URI follow-up

The adapter no longer requires the root xsi prefix to bind the conventional schema
URI. Seven SimpleXML layouts exposed 14 native mismatches; two actual planning
layouts exposed four. Bound xsi attributes remain metadata, including schema
locations, without changing unqualified settings or mode flags. Native tests retain
exact URI lexical bytes, decoded values, source origins and legacy setting views;
the process regression keeps a referenced PHP sentinel unexecuted with PHP absent
from PATH. Model/planning projections do not independently compare raw metadata.
See [ADR 0045](adr/0045-xml-namespace-metadata.md) and the compact
[evidence](../compatibility/baselines/xml-startup-compatibility.json).

This removes the previously recorded canonical URI restriction. Unbound/reserved/
empty-prefixed bindings, full namespace diagnostics, filesystem/startup/platform
acceptance and complete M1
remain open. There is no schema validation or external resource resolution.

## Relative XML include loading follow-up

The xsi include regression also exposed a lookup/loading handoff bug. Bare file
and directory references were found using the explicit cwd, then loaded using the
process cwd. Planning now uses the lookup cwd for relative Ruleset selections.
Two additional namespace-free differential layouts plus the xsi include resolve
six remaining planning mismatches after the URI change. A native test verifies
bare versus dotted paths with different targets and unchanged global cwd in both
modes. See [ADR 0009](adr/0009-ordered-filesystem-ruleset-plan.md). The plan corpus
now contains 217 layouts/434 observations. This does not complete filesystem or
platform acceptance.

Final validation for these two fixes passed 230 unit/integration tests, 18 doctests
and all nine implemented focused suites: 2,333 comparisons, zero mismatches. The
full parity command still reports its unimplemented-suite blocker. These results
do not establish completed M1 or ecosystem compatibility.

## Primary parser dispatch witness map

The [M1-01 map](../compatibility/m1-cli-coverage.json) records pinned Config source
anchors for all 49 inventory entries and 83 curated fixture receipts in both modes.
These counts describe per-feature references: a shared fixture can support several
entries, and reference counts are not added to parity comparison totals.
It distinguishes projected settings from complete process output/status evidence;
INI remains an approved rejection with known mismatches. It does not assert every
token in a fixture is reached or every conditional is covered. Review of source
and actual fixture argv selected the primary receipts, rather than copying the
first manifest reference (which can be a default or an earlier terminal action).

Thirty-five full-process spelling layouts add 70 matching observations. The
configuration command suite now contains 300 transactions/652 observations. Bare
value-required options reject, while bare report-width/report-file and empty named
report syntax follow the upstream named-report branch. Both mode outputs/status
and persistent bytes compare. Existing native behavior matched all new cases; no
runtime fix was needed. A native no-PHP regression checks exact errors and positive
controls on the platform test matrix. Status checks validate map inventory/modes,
case identities and transaction steps; upstream anchors still need pinned review.

The [new evidence record](../compatibility/baselines/cli-dispatch-coverage.json)
retains the initial oracle/native observations, final focused suite summaries and
source/tool/executable provenance. All 166 mode-specific mapped receipts were
verified against actual successful final observations.

The map is a starting point for conditional/protection/error paths and constructor
phase reconciliation. M1-01 stays partial; none of the other acceptance gaps is
closed by this coverage work.

## Qualified XML element follow-up

Bound prefixed roots now expose ordinary children. Prefixed child subtrees remain
explicit metadata with raw QNames, ordered attributes and original source ranges;
they do not become rule/config/argument/INI/autoload/file operations. Ordinary
lookup uses Directive::semantic_children consistently, including property arrays
and diagnostic overrides. Malformed metadata and resource limits still fail.
See [ADR 0045](adr/0045-xml-namespace-metadata.md) and the
[focused evidence](../compatibility/baselines/qualified-elements.json). Namespace
error recovery, declarations/encodings and the remaining M1 gates stay incomplete.


## Qualified XML diagnostic follow-up

Twenty-three negative-only command layouts cover bound namespace tag/attribute
and mixed lexical diagnostics. Recovery retains raw QName mismatch detection,
libxml's displayed-name distinctions, Unicode columns and ordered messages.
A conservative namespace guard leaves warning-bearing/unverified contexts
unmapped. Common absolute URI authority/path/query/escape forms now have coverage.
Unverified URI forms and failed namespace declaration attributes still need coverage. Parser acceptance is unchanged. See
[ADR 0046](adr/0046-qualified-xml-diagnostics.md); M1-02 remains partial.


## XML attribute separator and recovery follow-up

Native parsing now rejects adjacent quoted attributes that require whitespace,
including inside inert metadata. Three model layouts exposed six validity
mismatches. Twenty-two CLI layouts exposed 42 output mismatches for inherited
namespace attribute syntax and duplicate-before-fatal cascades. Those scoped
cases now match. Completed declarations and incomplete bound namespace tags
have the follow-up coverage below; failed declarations and warning recovery remain open. See
[ADR 0047](adr/0047-xml-attribute-recovery.md); M1-02 remains partial.


## Completed namespace declaration recovery follow-up

Lexical recovery and namespace validation now share completed borrowed attribute
records. Valid declarations before later syntax errors, incomplete qualified tags
and quoted-attribute EOF have scoped exact diagnostics. Twenty-five command
layouts cover those paths; the initial 22 exposed 44 mismatches. Failed namespace
declarations, warning-bearing bindings/aliases and unverified URI forms remain
open. See [ADR 0048](adr/0048-namespace-declaration-recovery.md); no M1 promotion.


## Expanded-name attribute warnings follow-up

Known alias warnings now render in order with a verified fatal error in the same
document. Warning-only XML remains accepted. The conditional duplicate QName
rescan follows the oracle's libxml2 2.13.9 source with its MIT notice retained;
no native libxml runtime dependency is added. Twenty-six negative CLI and three
positive model layouts cover the reviewed boundary. Other namespace warnings,
failed bindings/declarations and cross-document warning isolation acceptance remain open.
See [ADR 0049](adr/0049-expanded-attribute-warnings.md); M1-02 stays partial.


## Warning isolation across XML includes

Eight full-process layouts verify cleared warnings after successful parent,
intermediate and sibling parses, including repeated includes and Unicode paths.
A failing document retains its own warning list. Existing native behavior matches,
so no cross-document accumulation state is added. The command oracle admits only
exact local chains ending in malformed XML; source bytes remain unchanged.
See [ADR 0050](adr/0050-xml-warning-isolation.md). Other namespace classes and M1
acceptance requirements remain open.

## Relative namespace URI diagnostics

Twenty malformed layouts verify default relative-URI warnings before later
lexical/tag/EOF errors, quiet relative prefixed bindings, expanded-name alias
identity and nested/reset/inherited scope. Source positions retain Unicode,
BOM and CRLF behavior. Initial execution exposed 38 mismatches across the 40 new
observations; final paired execution matches. Native XML acceptance is unchanged,
warnings alone remain valid and no URI is fetched. Exact negative-only oracle
admission and malformed/resource regressions remain in place. See
[ADR 0051](adr/0051-relative-namespace-diagnostics.md). Failed declarations/bindings,
invalid/unreviewed URI diagnostics and the other M1 acceptance areas remain open.


## Development standard XML catalog

Seven unchanged pinned rulesets, their license and source hashes are retained as
compact native development metadata. The explicit dev-catalog command prepares
the default Cargo installation layout without PHP or the ignored oracle checkout.
It preserves configuration, rejects conflicting bytes/symlinks and has a read-only
check mode. Model coverage adds fourteen observations; exact informational
listings add six command observations, including a configured third-party root.
Native name/default/project selection and no-PHP CLI output have regressions.
CI prepares/checks the layout on Linux, macOS and Windows. See
[ADR 0052](adr/0052-development-standard-catalog.md). M1-05 remains partial:
listing metadata does not implement sniffs, full standard expansion or analysis.


## Deferred missing-reference startup failures

Fourteen full-process layouts verify ordered/duplicate/mode-filtered missing
references, nested/repeated includes, exclusions, source spelling and fatal XML/
file-input priority. Initial 28 observations all mismatched. Startup applies XML
settings before finalizing the cached lookup failures. Public successful planning
APIs expose no blocking state. Six additional planning layouts verify plural
messages, selected-root order and a selected path whose registration remains
unverified. Every oracle case retains an exact declared error count. See
[ADR 0053](adr/0053-missing-reference-aggregation.md). That checkpoint recorded
mixed invalid-type mismatches in both modes; the later four-class slice below
resolves those observations. Broader filesystem/platform/registration acceptance
remains open. M1-03 stays partial.


## Four-class pre-registration configuration caches

Missing/reserved references, invalid message types and legacy array declarations
now retain their complete reviewed processing order, duplicates and multiline
formatting. Eighteen command and eight planning layouts add 52 observations;
initial execution exposed 50 mismatches, with inactive controls already matching.
The two previously recorded mixed-cache observations now match in both modes.
Public table mutation still returns the first error and rolls back, while private
startup preparation collects cached errors and preserves fatal XML/input priority.
Exact message counts, raw bytes, resource bounds and no-PHP process behavior have
regressions. See [ADR 0054](adr/0054-cached-configuration-diagnostics.md). General
collector behavior, registration outcomes and broader startup/platform acceptance
remain open. M1-03 stays partial.


## Development catalog acceptance closeout

The unchanged M1-05 criteria now have an explicit evidence map. Four constructor/
selected-XML layouts match in both modes; the native compound regression loads
real configured XML, verifies default/project/explicit precedence and preserves
source/data bytes. Actual and isolated debug/release listings match with catalog/
config bytes unchanged. Retained metadata/license and prior native matrix receipts
remain linked. M1-05 closes for default development catalog/layout/discovery.
Filesystem/platform failures, registry/analysis and distribution retain their
original owners; no parent standard feature is promoted. See
[ADR 0055](adr/0055-development-catalog-acceptance.md). M1 remains incomplete.


## Missing and non-file standard validation

Twelve layouts verify Runner rejection before XML loading in both modes, adding
24 observations that already matched native behavior. Directories with XML-like
names, non-file ruleset.xml entries, wrong/backup extensions, missing parents and
regular-file parents retain exact stderr, empty stdout, status 16 and absent config.
An earlier invalid installed marker remains unread because every selected standard
is validated first. Exact fixture admission and input-byte checks preserve oracle
safety. See [the evidence](../compatibility/baselines/nonfile-standard-validation.json).
Unreadable config/XML, permission failures, symlinks and platform-native oracle
acceptance remain open. M1-03 is partial and M1 remains incomplete.


## Unreadable persistent configuration decision

A real unreadable-file probe found a known mismatch in both command modes. Pinned
PHP 8.5.12 throws an uncaught TypeError from upstream Common::isReadable's
fclose(false), exiting255 before the intended config error. Native Comb emits
its explicit unreadable-config error and exits16. Both leave the literal config
unchanged. [ADR0056](adr/0056-unreadable-config-php-failure.md) records the user-approved
native error/16 deviation. Both modes have real denied-read regressions; malformed
or executable literal config errors also identify the file and parser reason
without echoing contents. M1-03 remains partial.


## Ruleset read failures

Under the approved graceful configuration failure policy, unreadable selected or
included XML reports its canonical raw path and operating-system reason, exits16
and leaves source bytes unchanged. A typed Read error preserves the original I/O
cause. This intentionally differs from the pinned PHP warning/empty-document
transcript; the difference is retained rather than counted as parity. Both modes
have real denied-read native regressions. Adding the public error variant requires
exhaustive downstream matches to update. See [ADR0057](adr/0057-ruleset-read-errors.md).
Broader filesystem/platform acceptance and M1 remain incomplete.


## Symlink standard startup

Eleven full-process layouts in both modes verify physical target extensions,
canonical XML error paths and selection/validation/terminal order across dangling,
file/directory/chained and included aliases. The 22 new observations already
matched native behavior. Exact inert fixture admission rejects changed paths,
files and executable contexts; original bytes and raw link targets are checked.
See [the evidence](../compatibility/baselines/symlink-standard-startup.json).
Linux CLI observations do not establish native macOS/Windows PHP equivalence.
Broader inaccessible-parent, metadata, root and write failures remain open;
M1-03 and M1 remain incomplete.


## Inaccessible startup parents and catalogs

The approved graceful-failure policy retains explicit native error16 for a config
symlink with an inaccessible parent, where pinned PHP ignores config. Unreadable
catalog roots now identify their lexical path and I/O cause rather than emitting
a pathless native error or imitating PHP's uncaught DirectoryIterator exception.
Both commands have real denied-access regressions with bytes, links and permissions
preserved. The new public DirectoryRead variant requires downstream match updates.
See [ADR0058](adr/0058-startup-permission-errors.md). Differences remain separate
from passing PHP comparisons; broader M1-03/platform acceptance remains open.
