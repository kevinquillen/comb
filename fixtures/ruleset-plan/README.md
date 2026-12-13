# Ordered ruleset plan fixtures

Two hundred twenty-five small original layouts run in both PHPCS modes for 450
observations. XML
contents are specified in cases.json; every listed sniff file is generated with
fixed inert text. No PHP fixture source or extension code is supplied.

Original cases call actual processRuleset on an object created without its
constructor; selected-root cases use the intercepted real constructor described below. XML processing, lookup and own-directory expansion run normally;
sniff registration and execution never run. Preflight checks every XML document,
including inactive/unvisited branches, and admits only descriptions, raw fixture
config data, installed_paths, plain references and the reviewed deferred-argument
subset, property groups/array elements and severity/type/message overrides.
Internal message references and implicit four-part message selection are admitted.
Rule exclusions and raw global/per-rule pattern declarations are admitted; other
rule children and executable directives remain outside this probe. A rule with no ref remains skipped as upstream specifies.
Named targets are checked against every admitted path setting to prevent a
bundled or external standard escaping the disposable fixture.

Comparisons cover ordered visited documents, final sniff paths, final lookup
history, one effective fixture_value, installed roots, and rule-reference visit
order/depth. Rule order comes from actual verbose Processing rule messages sent
to an isolated memory stream; a known two-rule case verifies that this observer
sees both entries. No terminal/status output contaminates the JSON result.
Only known absolute case, workspace and installation roots are normalized.
File order and duplicate occurrences are compared exactly, without sorting.

Cases cover own-sniff priority, category selection, nested/repeated includes,
standard-directory references, history from XML visits and explicit sniff files,
config changes affecting later categories, mode filters, empty directories,
hidden/abstract sniff names and missing ref directives. A mixed bare/absolute
reference case confirms that deduplication happens before canonicalization:
distinct lexical inputs can yield repeated canonical paths. An XML file inside
a Sniffs directory is inspected by preflight but not parsed by the real scanner.

Argument cases capture Config::setCommandLineValues calls rather than applying
them. The admitted long options also include file-list, stdin-path, report, encoding and standard;
file targets and stdin content are not selected/read by this raw-plan probe.
This capture-only probe still excludes XML file directives because their actual
argv inclusion depends on applied Config state. The argument-settings suite
verifies that conditional application with real Config; native unit tests also
check the plan's separate file_defaults tokens and origins. The Config subclass delegates only trusted constructor options to its
parent parser. Batches are compared after included documents, with physical cwd,
depth and hexadecimal argv bytes. Tests cover alias/depth suppression, partial
short-cluster filtering, equal-depth duplicates, sibling and nested batch order,
missing/empty values, raw Unicode/whitespace and mode flags. severity versus
warning-severity and quiet versus progress deliberately remain distinct keys in
this raw selection phase. Effective scalar settings, protected CLI overrides,
value validation and path coercion are not compared or implemented here.

Property cases compare final target/name insertion order, integer/string keys,
scalar conversion, array values, declaration scope and extension policy. The
oracle reads actual processRule metadata and calls actual getRealPropertyValue
through reflection. It never creates a sniff instance. Numeric strings remain
strings; empty, true, false and null strings are converted after PHP trimming.
Tests cover negative append indices, duplicate keys, replacement/extension,
mode flags at each level, first-group selection, standard/category/file scopes,
repeated references and parent-after-child precedence. Explicit key/value tags
preserve order and distinguish PHP integer keys from raw byte strings in JSON.
One reviewed legacy comma-array case compares the exact blocking library message;
expected errors must be present and singular. Other oracle failures stop the suite.

Override cases compare signed severities, validated error/warning types and raw
message bytes, distinguishing absent fields from empty messages. They cover PHP
numeric prefixes, decimal/exponent conversion and integer bounds; lowercase type
conversion without trimming; first-child/mode behavior; included-rule precedence;
and shared target ordering when properties and overrides are interleaved. Actual
processRuleset applies the implicit 0/5 severity changes for four-part references,
including previously selected and own-directory sniffs. Internal message codes
select no PHP files. Four additional reviewed invalid-type cases compare exact
blocking messages, including lowercase/whitespace handling. Expected errors must
still be singular; this is not full CLI error aggregation or emitted diagnostics.

Exclusion cases cover sniff/category/standard/directory/file selection, mode flags,
missing names, duplicates, later includes and per-document scope. Four-part names
set message severity to zero without resolving a file, even with empty components
or an unknown sniff prefix. Other exclusions use actual reference expansion and
filter lexical paths before canonicalization. Exclusion rulesets can affect config,
argument batches, properties and overrides. They run at depth + 3; includes run
at depth + 2. History from an explicit excluded file remains available to later
lookups. Previously applied metadata is retained even when a sniff is removed.
Two new expected errors compare exact missing/empty reference library messages.

Native tests additionally cover source retention, exclusion origins, cycles,
missing targets and executable directives reached through exclusion XML. Direct
rules::Table application still rejects exclusion children: only the planner
resolves their structural effects before applying explicit metadata. Exclusion
paths share the plan's 100,000-selection budget. All failures return no plan.

Pattern cases observe actual getIgnorePatterns/getIncludePatterns maps, preserving
PHP integer/string keys and the mixed global-string/per-rule-array shape. Rule
exclude patterns apply after properties, followed by rule include patterns. Global
excludes apply after document rules and argument batches, regardless of where they
appear in XML. All active pattern children participate. Missing types default to
absolute; explicit empty/unknown types and whitespace are retained. Duplicate keys
replace values without changing insertion position. Tests cover scopes, repeated
references, nested and excluded XML, modes, decoding and a global replacing a rule
map at the same key. Invalid regex text is deliberately retained as metadata.

These are declaration tests only. Regex translation, compilation, path matching,
include/exclude match precedence and native diagnostic suppression are not covered
or implemented here. Patterns never filter the plan's sniff implementation files.
An existing global scalar followed by rule patterns at the same key fails explicitly
rather than emulating PHP string-offset mutation. Native tests verify this failure,
transactional batches, malformed public-model nodes and the shared operation limit.

Native tests additionally cover append overflow with rollback, unsupported scalar
extension and inline name[] binding, raw-byte trimming and the operation budget.
Explicit rule-setting applications are transactional, with 100,000 cumulative
override/property/pattern assignments and element operations per shared table. Sniff schema checks, class-default array merging,
inline name[] binding, full CLI error aggregation/rendering and native sniff
execution remain pending. Extending a scalar fails explicitly rather than
reproducing PHP warnings or partial mutation. XML bytes retain the original
unconverted declarations and source locations.

Native tests additionally cover source origins, per-rule new-sniff differences,
unsupported operations, missing-reference errors and cycles. These are not claims
of complete property binding, override or CLI error parity. Directory/read/selection
bounds fail the whole plan rather than returning partial work. The plan retains
original XML bytes and is not an executable native rule registry. Plan.rule_settings
holds the unified table; properties::Table remains an alias of rules::Table.

Run cargo xtask parity --suite ruleset-plan, optionally with --oracle-only, after
pinned oracle setup on Linux. Raw workspaces/process captures remain ignored in
.artifacts/. Only compact fixture definitions and reviewed summaries are tracked.

Sixteen runtime layouts initialize reviewed fixture_value/installed_paths data and
apply actual --runtime-set calls before XML traversal. The observer delegates
only those trusted initialization calls to Config; XML argument calls remain
capture-only. Static config data resets per case. Runtime installed paths receive
the same confinement and named-target checks as XML and initial paths before any
runtime protection is enabled. No custom option or extension code is admitted.

Cases cover protected values (including empty), duplicate runtime assignments,
stored values retained/overridden, independent keys, repeated XML configs, depth,
mode filters and installed-path changes affecting later named references. XML path
values use the existing installation-relative @REL@ placeholder for equivalent
host/container layouts. An initial @CASE@ XML path attempt correctly failed the
oracle confinement guard and was corrected before the successful baseline.

Native comparisons use Plan.runtime for effective fixture values and installed
roots. The depth-selected resolution.configs remain source declarations and may
contain runtime-blocked values. Native tests verify that distinction, retained
protection history, unsupported protected path values remaining inert, immutable
input snapshots, data limits, unsupported path bytes and failed traversal rollback.
Runtime config does not restore already initialized CLI settings or write files.
Runtime-set inside XML arguments and complete constructor/startup assembly remain
unsupported. XML standard catalog application is covered by argument-settings. No native linting is established.

Four standard-argument layouts extend raw token/depth/mode capture. The observer
still intercepts XML Config calls, so this suite does not claim effective name
casing or catalog application; argument-settings and native XML standard tests
verify those values and per-batch installed-path snapshots.

Sixteen selected_standards layouts use the real Ruleset constructor through a
trusted subclass whose registerSniffs immediately throws a capture exception.
Constructor path resolution, display-name concatenation and XML traversal run;
registration/listener population and sniff loading do not. Existing cases retain
their direct processRuleset boundary. Both probes preflight every XML file and
confine every selected target before construction. Missing selections run actual
Runner::init only after proving it will fail its initial standard validation, so
its first diagnostic and full captured exception come from upstream.

Cases compare selected files across top-level roots, repetition, directories,
installed names, XML.dist, Unicode/spaces, display names (including empty names),
shared config/depth/history/properties, runtime protection and pre-resolved roots.
One root can change installed_paths for a nested reference without redirecting the
already resolved later root. Top-level sniff arrays concatenate without global
deduplication, matching the pre-registration boundary. Native tests independently
cover all-root validation before malformed XML, immutable input, cycles and bounds.

The shared trusted helper is compatibility/oracle/selected-rulesets.php; its hash
is retained separately from each calling adapter. Constructor autoload search-path
registration happens only in the PHP oracle; no sniff source is loaded. Native
plans retain namespace metadata without executing or registering it. Full Runner,
registration, native diagnostics, extension execution and analysis remain outside
this evidence. Unix installed-marker symlink behavior has a separate pinned PHP
probe and native regression: canonical lookup and Runner validity are distinct.

Four sniff-argument layouts admit --sniffs and --exclude through the reviewed XML
argument preflight. They compare raw tokens, depth selection, missing values and
mode filters. This plan probe captures Config calls rather than applying those
lists. Effective settings and pre-registration snapshots are compared by the
argument-settings suite. Sniff implementation files are not filtered here.

Three passive-argument layouts capture ignore/basepath/suffix/ignore-annotations
XML tokens, missing values and mode filters. This observer intercepts Config calls;
argument-settings separately verifies effective values. Pattern matching, report
path stripping, annotation processing and fixed-file output remain unimplemented.

Three destination layouts admit report-file and report-name arguments, including
bare values and mode filters. The observer captures Config tokens without opening
outputs or loading reports. Effective destinations and merges are compared in
argument-settings, while config-commands checks full terminal-process diagnostics.

Three generator layouts capture raw arguments, bare syntax and mode filters. This
observer intercepts Config calls; argument-settings separately compares effective
selection/validation. Admission of generator metadata does not implement generator
classes, rendering or output. Executable extension contexts remain unsupported.

Two action-flag layouts capture short ae arguments and mode filters. Effective
Config values are compared separately by argument-settings. Their admission does
not implement interactive checking or explanation, and early-exit/INI short flags
remain outside deferred planning.

Three filter layouts capture named/bare arguments and mode filtering. Effective
values and errors are compared by argument-settings. Planning stores only filter
selection metadata; FileList class/path resolution and execution remain separate.

Three bootstrap layouts capture raw path-list arguments, bare syntax and mode
filters. Effective paths/errors are compared in argument-settings. This probe
intercepts Config calls and does not resolve or include bootstrap files itself.

Three namespace layouts expand the suite to 213 layouts and 426 observations.
Actual processRuleset compares include/config/argument ordering and mode filtering
with bound qualified metadata, schema-prefix aliases and default namespace resets.
Qualified local names do not override unqualified PHPCS settings or references.
No schema is fetched or PHP fixture code registered. Namespace metadata source
ranges remain native-unit evidence, not fields in this planning projection; see
[ADR 0045](../../docs/adr/0045-xml-namespace-metadata.md).

Two xsi layouts expand the suite to 215 layouts and 430 observations. Non-schema
xsi URIs remain metadata across an include and config/argument ordering; qualified
mode attributes do not change the unqualified PHPCS mode filters. URI syntax
warning behavior and raw metadata spans are outside this planning projection.

Two bare file/directory include layouts expand the suite to 217 layouts and 434
observations. The supplied cwd differs from the native process cwd. A relative
Ruleset selection must be loaded from that supplied cwd, matching lookup, while
dot-prefixed references retain their ruleset-parent base. Native tests distinguish
bare and dotted paths with conflicting cwd/parent targets in both modes without
changing global cwd. This handoff previously failed after a successful lookup.

One Unicode namespace include layout brings the suite to 218 layouts and 436
observations, retaining argument and include order without executing PHP fixtures.

Seven qualified-element layouts exercise actual processRuleset behavior for
prefixed roots and included roots, ignored rule/config/argument/INI/autoload/file
directives, custom subtrees, same-URI aliases, array/property/override controls
and leaf metadata. Oracle preflight continues to inspect the same ordinary
SimpleXML child view as upstream; hidden XML remains well-formed, DTD-free input.
No arbitrary PHP files are supplied. The native no-PHP process test independently
keeps a referenced sentinel unchanged and unexecuted. This does not establish
namespace diagnostic or executable extension parity.


Six missing-reference layouts add twelve observations, bringing the suite to 462.
They compare every cached message in order, with exact expected counts for plural
failures. Singular cases retain the original one-message requirement. Includes,
exclusions, duplicates, multiple selected roots and an inert selected sniff path
are covered without registering or executing PHP. See
[ADR 0053](../../docs/adr/0053-missing-reference-aggregation.md).


Eight four-class cache layouts add sixteen observations, bringing the suite to 478.
They compare every error with exact declared counts, including repeated properties,
nested processing, internal overrides and category expansion to multiple targets.
All sixteen initially mismatched. No PHP sniff is registered or executed. See
[ADR 0054](../../docs/adr/0054-cached-configuration-diagnostics.md).
