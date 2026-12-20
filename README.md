# Comb

Comb is a behavioral Rust port of PHPCS and PHPCBF. The initial M1
CLI/configuration slice is in progress after the Phase Zero bootstrap.
The repository contains native informational entry points, development tooling,
an upstream inventory, and oracle baselines. A limited native rule pipeline is
available through a limited native phpcs preview and development tooling. Complete
CLI analysis, bundled standards and fixing remain unavailable.

Existing XML rulesets and upstream CLI behavior are the compatibility contract.
Optional TOML configuration follows core parity. No compatibility or speedup is
claimed beyond the explicitly tested scopes.

## Native CLI preview

The normal binary now supports the first native rule through shared XML startup:

```sh
cargo run --bin phpcs -- -q --report=json --standard=fixtures/engine/line-endings-ruleset.xml fixtures/engine/example.php
```

This preview accepts explicit PHP/inc files, quiet JSON output and default check
settings. Local XML includes, property precedence and XML file defaults use the
shared planner. Duplicate physical files are checked once. It exits 1 for the
example's deliberately mismatched line ending. PHP and Docker are not required.
Only `Generic.Files.LineEndings` and bounded PHP token profiles are
implemented, including bounded named functions with empty parameter lists and
simple calls with their token maps, unbracketed namespaces, ungrouped imports
and qualified names, closed annotation-free docblocks and bounded named class/trait
scopes with simple methods, long/short array expressions and access, and bounded
properties/untyped class constants and ordinary named signatures with simple,
nullable or flat union/intersection types and admitted defaults/returns, braced if/elseif/else maps, and
bounded arithmetic/coalescing/static access, named construction, throw expressions, current/legacy casts, simple globals and include/require
expressions with magic constants and concatenation, ordinary assignment/bitwise/
shift/logical/inc-dec/instanceof operators, expression references and bounded
braced foreach with ordinary variable/key/reference targets and break/continue,
and parenthesized empty/isset/unset constructs. Tested literal/contextual/callable
type atoms retain their PHPCS identities. Ordinary anonymous/static closures retain
separate lexical/mapped identities and scopes. Final variadic parameters, call/array
unpacking and first-class callable forms retain their token fields; captures, arrows,
DNF/reference declarations and broader defaults remain gaps.
Mago supplies the raw tokens; Comb adapts PHPCS metadata.
Whole bundled standards,
general syntax, fixing, annotations,
directories, stdin, other reports, overrides, filters and alternate processing
settings fail explicitly. Do not infer full PHPCS compatibility from this preview.

The separate developer helper remains available with
`cargo xtask lint --standard fixtures/engine/line-endings-ruleset.xml fixtures/engine/example.php`.
It emits JSON and exits 1 for the deliberately mismatched line ending. This
single-rule development path uses the shared XML model without PHP or Docker;
see [its supported scope and blockers](fixtures/engine/README.md).

```sh
cargo build --workspace --locked
target/debug/phpcs --help
target/debug/phpcbf --version
```

Both commands support help aliases, version output, presentation width/colors,
and unknown-option errors. Ordered argument processing follows the pinned
upstream, including early help/version exits and first-value precedence.
Version output identifies the upstream compatibility target, not complete PHPCS
support. Help retains upstream descriptions of the target CLI; other listed
features remain unimplemented and return explicit errors. Native persistent
config commands are available as described below. Full analysis/fixing, bundled standard support, complete default/startup
composition and bootstrap scripts remain pending.
Executable PHP configuration is rejected without execution.

The configuration library also implements project XML selection from already
processed standard options. It preserves upstream filename/ancestor precedence,
explicit overrides, and symlink behavior in the tested Linux cases. Selection
is separate from parsing. The library now also parses an ordered, unresolved
XML model, retaining duplicate directives, raw source values, and relative-path
bases. A library resolver now traverses explicit local XML includes and collects
raw config assignments with depth precedence. Whole named standards can be looked
up using resolved roots or an explicit installation context. The latter applies
installed_paths preprocessing and XML assignment precedence in isolated state.
A filesystem selector locates category/sniff references without loading code.
The library can now build an ordered plan for plain rule references, including
own sniffs, nested standards and lookup history. Reviewed XML arguments are
retained as deferred argv batches with alias/depth selection. A separate settings
API now applies the reviewed batch subset with value coercion and protected CLI
state. The plan also retains typed rule properties, PHP array keys, declaration
scope and extension precedence. One ordered table now also holds severity, type
and message overrides, including internal message codes and four-part message
selection. Rule exclusions now filter sniff selections or set message severity,
including the side effects of referenced exclusion rulesets. Global and per-rule
pattern declarations now retain their raw maps, modes and replacement order. Regex
compilation/path matching, sniff property validation, class-default merging,
complete persistent-default/startup integration, remaining options and general native
execution remain pending.
The settings API also selects positional/list targets and records stdin requests
and paths. It reads bounded file lists and offers explicit Unix stdin capture,
while target source files remain unread;
explicit regular-file targets and XML file defaults now reach the native preview;
stdin and general discovery remain unsupported. XML file defaults are
retained as conditional batch inputs and applied only when earlier CLI/nested
batches have no file targets, before the current batch changes that state.

A future `comb` command will expose `lint` and `fix` alongside the compatibility
binaries. `comb scan` is reserved for separate future PHPStan compatibility;
PHPStan and NEON remain outside the current PHPCS/PHPCBF milestones. These Comb
subcommands are not implemented yet.

## Development

Rust 1.96.0 is pinned in `rust-toolchain.toml` and CI. Use rustup so the pinned
toolchain is selected. Oracle tooling currently requires Linux, Docker, Git,
and curl. Rust unit tests do not require PHP or Docker.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
```

Eight pinned source probes from Drupal, WordPress, Symfony and Laravel now
exercise the real CLI with the single LineEndings rule. Run `cargo xtask projects fetch`, then `cargo xtask projects verify` and
`cargo xtask parity --suite project-probes`.
The baseline has one matching silence-file control and seven explicit syntax
rejections. Namespace/import and docblock work now advances the probes to
casts, construction/throw, global and require_once
syntax. These gaps guide the
next tokenizer work; see the
[project probe scope and inputs](fixtures/projects/README.md).

The primary oracle is PHPCS 4.0.4 at
`bbdc3d0532623e21838b7041a4364383a8126f96`, running PHP 8.5.12.

```sh
cargo xtask upstream setup
cargo xtask upstream verify
cargo xtask upstream test
cargo xtask upstream capture
cargo xtask upstream cli-data --check
cargo xtask inventory --check
cargo xtask coverage --check
cargo xtask status --check
cargo xtask parity --suite cli-info
cargo xtask parity --suite config-discovery
cargo xtask parity --suite xml-model
cargo xtask parity --suite xml-includes
cargo xtask parity --suite reference-lookup
cargo xtask parity --suite ruleset-plan
cargo xtask parity --suite argument-settings
cargo xtask parity --suite persistent-data
cargo xtask parity --suite config-commands
cargo xtask parity --suite native-cli
cargo xtask parity --suite tokenizer-functions
cargo xtask parity --suite tokenizer-namespaces
cargo xtask parity --suite tokenizer-docblocks
cargo xtask parity --suite tokenizer-classes
cargo xtask parity --suite tokenizer-arrays
cargo xtask parity --suite tokenizer-members
cargo xtask parity --suite tokenizer-signatures
cargo xtask parity --suite tokenizer-conditionals
cargo xtask parity --suite tokenizer-expressions
cargo xtask parity --suite tokenizer-construction
cargo xtask parity --suite tokenizer-casts
cargo xtask parity --suite tokenizer-loading
cargo xtask parity --suite tokenizer-operators
cargo xtask parity --suite tokenizer-iteration
cargo xtask parity --suite tokenizer-constructs
cargo xtask parity --suite tokenizer-types
cargo xtask parity --suite tokenizer-closures
cargo xtask parity --suite tokenizer-ellipsis
```

Setup downloads the pinned upstream release and Bashunit, builds the oracle
container, and installs locked PHPUnit dependencies with Composer plugins and
scripts disabled. It does not install host PHP or change system configuration.
The ignored `.upstream/` directory holds local source, dependencies, and tools.
The lockfile, upstream license, inventory, compact fixtures, and reviewed result
summaries remain tracked. Generated captures, copied workspaces, and benchmark
reports go to ignored `.artifacts/`. CI archives full captures for debugging;
they are not needed to run the native unit and snapshot tests.

The focused `cli-info` suite compares both native commands with fresh PHP oracle
runs on disposable copies of the same fixture. It checks stdout/stderr bytes,
exit status, timeouts, and unexpected file changes without normalization. It
currently requires Linux Docker with closed stdin and fixed locale. Native
snapshot tests are configured on Linux, macOS, and Windows; they adapt only
PHP_EOL in the stored Linux screen output. Real Windows/macOS PHP differential
runs and interactive terminal probes remain pending. CI retains parity evidence
on success and failure. This initial suite is not the complete CLI/config suite.

The separate `config-discovery` suite compares 61 structural library observations
with upstream Config on disposable trees. It observes ordered standard names
and fixture-relative selected paths, retaining raw oracle captures. It includes
raw standard-option repetition, PHP trimming, comma splitting and casing against
a supplied or natively enumerated installed-name catalog. Enumeration preserves
per-root natural order, duplicate precedence and Generic handling. Full CLI
integration remains pending. Inputs, file bytes and symlinks are specified in the
[discovery fixtures](fixtures/config-discovery/README.md). XML interpretation,
persistent config, unprivileged permissions, and platform parity remain pending.

The `xml-model` suite compares 92 ordered-input observations with SimpleXML and
the pinned mode predicate, including four unchanged upstream fixtures. It checks
unresolved values and malformed-input rejection, not include resolution, property
coercion, execution, or XML CLI diagnostics. See the
[XML input fixtures](fixtures/xml-model/README.md) for scope and explicit limits.

Unix library callers can now capture nonterminal stdin after CLI settings and
before XML batches, preserving meaningful raw bytes. Capture uses the existing
pinned rustix crate for readiness waits and fails explicitly above 8 MiB.
Interactive terminal handling, Windows constructor probing, the later engine read
and native CLI integration remain pending. See
[ADR 0020](docs/adr/0020-constructor-stdin-content.md).

The focused `xml-includes` suite compares 74 observations of local/named
traversal, installed roots and controlled config precedence using the real
upstream ruleset processor. See
[include fixtures](fixtures/xml-includes/README.md) for its explicit boundaries.

The focused `reference-lookup` suite compares 96 filesystem selections, history
updates and raw lookup errors. XML processing is intercepted and PHP fixture
files are never loaded. See [reference fixtures](fixtures/reference-lookup/README.md)
for the scope and traversal limits. Finding a sniff does not enable analysis.

The `ruleset-plan` suite compares 450 observations of XML processing, final sniff
ordering, raw patterns, exclusions, arguments, properties and overrides without
registration or execution. See [plan fixtures](fixtures/ruleset-plan/README.md)
for the supported subset and remaining limits.

The `argument-settings` suite compares 872 supported Config outcomes, including
CLI/XML precedence, numeric coercions, cache paths, input targets and validation
failures. See
[settings fixtures](fixtures/argument-settings/README.md) for exact scope and gaps.

See [the M1 audit](docs/m1-audit.md) for current CLI gaps and evidence boundaries,
and [the exit checklist](docs/m1-exit-checklist.md) for the remaining acceptance work.
The [generated status](docs/status.md) shows declared state and recorded evidence;
follow [the maintenance workflow](docs/status-maintenance.md) when changing it.
See [the roadmap](docs/roadmap.md) for completed foundations and the remaining
implementation milestones.

The planned diagnostic, real-project and performance gates, including their
GitHub Actions split, are described in [the testing plan](docs/testing.md).
These future gates do not imply stable CLI linting or complete standard support.

Upstream tests run in disposable container copies with networking disabled and
the real repository mounted read-only. Git-dependent tests only modify those
copies. Upstream skips and PHPUnit deprecations are retained in the captures.
Do not treat upstream suite success as native parity.

`cargo xtask inventory` creates the initial manifest and refuses to overwrite an
existing one. Use `--check` thereafter. `cargo xtask coverage` regenerates the
coverage table from explicit feature statuses. Native implementation paths and
differential test IDs must accompany any future passing status.

```sh
cargo xtask bench --oracle --corpus phpcs-source --workers 1 --runs 15
```

This captures an upstream-only baseline with three warmups, monotonic timing,
identical quiet JSON reports, per-file hashes, raw samples, and provenance.
Docker startup is outside the per-sample timing. Results are informational
workstation measurements. Native comparisons and framework corpora are pending.

`cargo xtask parity --suite all` and unimplemented suites still exit with clear
blockers. The focused informational CLI result is not a complete core-parity
gate. No release or publishing pipeline exists.

See [the compatibility coverage](compatibility/COVERAGE.md),
[baseline notes](compatibility/baselines/README.md), and
[the oracle decision](docs/adr/0001-pinned-oracle.md).

The `persistent-data` suite verifies 22 literal CodeSniffer.conf data cases,
including byte-exact serialization against the pinned Config writer format.
The native data API reads only literal string-valued arrays and rejects executable
PHP, interpolation and unsupported values. The codec has no filesystem effects;
native file operations/commands are covered below. Runtime protection and restored
presentation are integrated for the supported native prefix. See [ADR 0021](docs/adr/0021-literal-persistent-config-data.md).

Native `phpcs` and `phpcbf` now support `--config-set NAME VALUE`,
`--config-delete NAME` and `--config-show` through the supported informational
prefix. For example, `cargo run --bin phpcs -- --config-show` displays stored
literal data; `cargo run --bin phpcs -- --config-set report_width 120` persists it.
The Cargo development layout uses `target/CodeSniffer.conf`; a packaged executable
under `bin/` uses its package root. Commands preserve raw value bytes, exact writer
format and immediate exit behavior without PHP. Existing persistent configuration
also supplies stored colors/report width to help/version requests. Full analysis
startup remains unavailable. See [ADR 0022](docs/adr/0022-native-config-commands.md).

`--runtime-set NAME VALUE` now updates per-run configuration data and protects its
first value against later runtime/set/delete attempts. Runtime changes leave the
already restored presentation in place. An unprotected config write serializes
all current data, including runtime values. The settings library also restores
its modeled defaults before CLI/XML batches without marking them CLI-protected.
Selection restoration is now modeled; full startup composition remains separate
work. See [ADR 0023](docs/adr/0023-runtime-config-defaults.md).

Native informational/configuration requests now accept `--standard=...`,
`--report=...` and `--encoding=...` before their terminal action. The shared
settings model restores and retains these selections, including standard casing
from actual installed roots, report key order and sticky performance timing.
Unknown selections remain data until later execution validation. The configuration
library also applies XML report and encoding arguments and eligible file defaults
with the same settings logic. XML standard selection also captures installed-path
context after includes and resolves names lazily from each batch cwd. Report files
and native analysis remain unsupported. See [ADR 0024](docs/adr/0024-standard-report-encoding-startup.md)
and [ADR 0025](docs/adr/0025-xml-report-encoding-settings.md).

The configuration planner accepts a loaded `Runtime` snapshot through
`includes::plan_with_runtime`. Runtime-protected keys block XML config changes,
including installed paths used by later references. `Plan.runtime` retains the
actual final data and protection history; `resolution.configs` retains the
XML declarations selected by depth, including blocked ones. This library API
preserves input state and writes no config file. Complete CLI/project startup
composition remains pending. See [ADR 0026](docs/adr/0026-xml-runtime-protection.md).

XML standard arguments and eligible file-default options now share CLI name
selection, including unknown names, last-nonempty standard precedence, and
runtime-protected installed paths. Empty/suppressed options do not enumerate a
catalog. Each batch retains its own path setting rather than using final config.
See [ADR 0027](docs/adr/0027-xml-standard-catalog.md). Supported constructor composition is described below.

`startup::initialize` now composes loaded literal defaults, supported argv/runtime
processing, current-catalog standard selection and project XML discovery. It returns
settings, protected runtime data and selection source together. Callers can then
capture selected nonterminal stdin and continue into XML planning/application.
Native nonterminal analysis requests use this constructor to validate supported
inputs, capture Unix nonterminal stdin, and load supported selected XML before
returning the explicit unavailable-analysis error. Informational/config commands retain their existing
terminal path. Remaining startup work includes remaining options/diagnostics and registry execution. See
[ADR 0028](docs/adr/0028-supported-startup-construction.md).

`startup::load` resolves the complete selected standard queue before reading XML,
then processes those roots in order with shared config, depth/history, metadata and
resource budgets. It returns root paths, concatenated display names, the plan and
applied settings. XML standard arguments cannot redirect the already selected queue.
No autoload code, sniff registration or analysis runs; unsupported directives fail
explicitly. Missing standards report validation errors. The development/package
layout can explicitly prepare the pinned bundled XML metadata with
`cargo xtask dev-catalog`. Configured external paths and project XML remain
supported; native sniff implementations are still unavailable, and there is no
automatic use of the oracle checkout. See
[ADR 0029](docs/adr/0029-ordered-selected-rulesets.md).

Modeled settings and targets now apply before informational/config actions in
upstream order. For example, `cargo run --bin phpcs -- --parallel=2 --version`
works without analysis. Short help clusters stop at the help alias; earlier
validation errors prevent later config writes. Explicit file lists validate when
reached, while terminal actions avoid constructor stdin/XML work. See
[ADR 0033](docs/adr/0033-terminal-prefix-settings.md) for the focused guarantees and
remaining unsupported contexts. This does not enable native linting.

`cargo run --bin phpcs -- -i` lists standard directories found in the current
package/configured roots, using upstream wording and ordering. PHPCBF supports
the same action. This is metadata discovery: an empty catalog succeeds, listed
standards do not imply native sniff execution. Development XML metadata can be
prepared explicitly; release packaging remains pending. See [ADR 0034](docs/adr/0034-installed-standards-command.md).

PHPCS generator selection accepts `Text`, `HTML`, and `Markdown` case-insensitively
and preserves the first accepted value. PHPCBF rejects the option as upstream does.
Selection can precede informational/config commands or occur in supported XML
arguments; documentation output is still unimplemented. See
[ADR 0035](docs/adr/0035-generator-selection-settings.md).

Native commands accept `-a` and `-e` as configuration requests before supported
help/version/config actions and in supported short XML arguments. Both flags are
metadata here: standalone interactive checking and ruleset explanation fail
explicitly while their engine actions remain unavailable. See
[ADR 0036](docs/adr/0036-action-request-settings.md).

Filter selection metadata preserves the first `--filter=` value, including empty
values, casing and whitespace. Supported terminal requests can follow the option
without resolving a class or path. Native filtering itself remains an explicit
unsupported action. See [ADR 0037](docs/adr/0037-filter-selection-settings.md).

Bootstrap configuration resolves and appends `--bootstrap=` path lists before
supported terminal actions and in supported XML arguments. Duplicates and empty
entries follow upstream Config behavior. Native PHP bootstrap execution remains
prohibited and fails explicitly. See [ADR 0038](docs/adr/0038-bootstrap-path-settings.md).

Native Comb explicitly rejects PHP `-d` and XML `<ini>` settings, including those
PHP would accept or ignore. PHP runtime settings have no automatic Rust equivalent.
This is an approved compatibility limitation; see
[ADR 0039](docs/adr/0039-php-ini-native-boundary.md). No PHP fallback is invoked.

Native CLI XML errors now reproduce pinned libxml messages and positions for empty
documents and invalid text before the first tag, including whitespace and UTF-8 BOM
cases. Other malformed XML retains explicit native errors; complete libxml error
recovery is not implemented. See [ADR 0042](docs/adr/0042-xml-document-start-diagnostics.md).

A bounded XML tag-error subset also preserves ordered mismatch, premature-EOF and
trailing-content diagnostics. Declaration, namespace, attribute/entity and incomplete
lexical errors remain outside that mapping. See
[ADR 0043](docs/adr/0043-xml-tag-diagnostics.md) for the exact verification boundary.

UTF-8 BOM source offsets also preserve empty-tag detection and original spans,
including valid BOM-prefixed rulesets with empty child elements.

Reviewed XML lexical errors also retain attribute cascades, entity/reference
messages, truncated tags/comments/CDATA and supported declaration diagnostics.
No entity resolver or PHP fallback runs. Unverified syntax keeps explicit native
errors; see [ADR 0044](docs/adr/0044-xml-lexical-diagnostics.md).

Namespace declarations, default resets, schema-prefix aliases and bound qualified
attributes are retained as source-aware metadata. Qualified local names do not
become PHPCS settings, and schema locations are never fetched. Bound qualified roots
expose ordinary child rules; prefixed child subtrees remain inert source-aware
metadata. Unsupported bindings still fail explicitly. See
[ADR 0045](docs/adr/0045-xml-namespace-metadata.md) for the model and Rust API changes.


Bound qualified XML failures now preserve reviewed local-name/QName mismatch
messages, Unicode columns and ordered recovery, including common HTTP/HTTPS
namespace URI forms. Namespace warning sequences and unverified URI/attribute
recovery remain incomplete. See
[ADR 0046](docs/adr/0046-qualified-xml-diagnostics.md) for the exact boundary.


XML attributes require separating whitespace, including inside inert metadata.
Reviewed malformed attributes under inherited namespace bindings preserve ordered
PHPCS diagnostic cascades and prior duplicate errors. Completed current-tag
declarations and incomplete bound namespace tags also retain reviewed diagnostics.
Failed declarations and full namespace warning recovery remain incomplete. See
[ADR 0047](docs/adr/0047-xml-attribute-recovery.md) and
[ADR 0048](docs/adr/0048-namespace-declaration-recovery.md).


Reviewed expanded-name attribute warnings retain their order alongside fatal XML
errors. Warnings alone never produce an invalid-XML diagnostic list. Native
parsing still preserves valid metadata. Successful-document warnings stay isolated
from later include failures in the reviewed CLI matrix; broader namespace warning
classes remain incomplete. See
[ADR 0049](docs/adr/0049-expanded-attribute-warnings.md),
[ADR 0050](docs/adr/0050-xml-warning-isolation.md) and the retained libxml2
translation notice in [third-party notices](THIRD_PARTY_NOTICES.md).

Reviewed relative default namespace declarations retain their warnings before
later fatal XML errors. Relative prefixed bindings stay quiet, matching PHPCS's
non-pedantic parsing. URI bytes remain data without network/schema lookup, and
warnings alone do not invalidate XML. Failed bindings and invalid/unreviewed URI
diagnostics remain incomplete. See
[ADR 0051](docs/adr/0051-relative-namespace-diagnostics.md).


For the default Cargo development layout, prepare the seven retained upstream XML
rulesets and list their discoverable standard names:

```sh
cargo xtask dev-catalog
cargo xtask dev-catalog --check
cargo run --bin phpcs -- -i
```

This uses 42,607 bytes of unchanged pinned ruleset XML plus its license/manifest,
without PHP or `.upstream`. Equal generated files are retained; changed files or
symlinks reject without overwrite. Configuration is preserved. The command does
not implement the standards' sniffs or enable linting. See
[ADR 0052](docs/adr/0052-development-standard-catalog.md).


Reviewed missing-reference startup failures report every missing reference in
order, retain duplicates and append the no-sniffs error when no sniff paths were
selected. Fatal XML and reached deferred file-input errors take precedence. This
does not enable analysis. The reviewed invalid-type, reserved-name and legacy
array-property caches now compose with missing references; registration-dependent
outcomes and broader startup acceptance remain incomplete. See
[ADR 0053](docs/adr/0053-missing-reference-aggregation.md).


The four reviewed pre-registration error classes retain their complete order and
duplicates, including multiple property errors and expanded target codes. Public
rule-table applications keep their first-error/rollback behavior; startup can
collect the errors before finalizing a failed request. Multiline messages preserve
platform line endings and one error prefix. See
[ADR 0054](docs/adr/0054-cached-configuration-diagnostics.md).


The development catalog/layout/discovery acceptance item (M1-05) is complete for
the default Cargo layout. Actual third-party/default/project XML selection and
debug/release listings have scoped verification. This does not enable native
sniffs or complete M1; filesystem/platform acceptance and registry/engine work
remain open. See [ADR 0055](docs/adr/0055-development-catalog-acceptance.md).


Unreadable persistent configuration stops Comb with a clear error and exit 16.
Malformed or executable literal config reports the file path and parser reason;
Comb preserves the original file and never executes its contents. The unreadable
case intentionally differs from the pinned PHP runtime's crash, as approved in
[ADR 0056](docs/adr/0056-unreadable-config-php-failure.md).
