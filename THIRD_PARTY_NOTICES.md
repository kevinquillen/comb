# Third-party notices

The native raw PHP lexer uses Mago syntax 1.40.0 and its locked dependencies.
Mago is copyright 2024-present Saif Eddin Gmati. We select its MIT option and
retain the full [license](compatibility/licenses/MAGO-1.40-MIT.txt).
See [ADR0060](docs/adr/0060-native-raw-lexer.md) for source review, exact versions,
dependency scope and the distinction between raw lexing and PHPCS adaptation.

The limited native PHPCS token adapter in `crates/tokenizer/src/phpcs.rs`
translates portions of the pinned PHP tokenizer and base Tokenizer position/tab
handling. These portions retain the PHPCS BSD-3-Clause notices below. Its
flat subset remains separate from bounded function/call mapping in
`crates/tokenizer/src/phpcs/mapped.rs`, which translates portions of Tokenizer's
createTokenMap, createParenthesisNestingMap, createScopeMap and createLevelMap,
including bounded named class/trait scopes and inheritance headers from PHP.php.
Array parenthesis/square links and reverse short-array retokenization translate
the same pinned base/PHP tokenizers under the existing BSD-3-Clause notices.
Bounded property/constant identity handling follows the same pinned PHP.php;
member admission in mapped/members.rs reuses these class scopes without PHP execution.
Ordinary signature/nullable identity handling follows the same pinned PHP.php and
base maps under these BSD notices; defaults and return statements are never executed.
Braced if/elseif/else scope maps and admitted predicates follow the same pinned
PHP/base tokenizers under these notices; conditionals.rs never executes conditions.
Arithmetic/coalescing and scope-resolution identities also follow the pinned
PHP.php standardisation/context rules under the same BSD-3-Clause notices.
Named construction/throw identities and contextual constructor names follow the same
pinned PHP.php rules under these BSD notices; no constructor or exception executes.
Current/legacy cast identities and cast tab handling follow PHP.php and the base
Tokenizer TOKENS_WITH_TABS list under the same BSD notices; casts never execute.
Global/loading/magic-constant/concatenation identities follow pinned PHP.php and
Tokens.php under these BSD notices. Native analysis never resolves included files.
Ordinary operator/expression-reference identities follow pinned PHP.php scalar
standardisation and ampersand retokenization under the same BSD notices.
Braced foreach scope/parenthesis/condition maps and break/continue identities follow
the pinned PHP/base tokenizers under these BSD notices; iteration never executes.
Empty/isset/unset identities and parenthesis owners follow the pinned PHP/base
tokenizers under these BSD notices; native analysis never evaluates their operands.
Flat compound-type operator retokenization and callable/contextual atoms follow
pinned PHP.php type detection under these BSD notices; type names never resolve.
Ordinary closure mapped retokenization and condition-code cleanup follow pinned
PHP.php processAdditional under the same BSD notices; closures never execute.
Ellipsis identities for variadics, unpacking and first-class callables follow pinned
PHP.php/Tokens.php under these BSD notices; arguments/callables never execute.
Closed docblock splitting in `crates/tokenizer/src/phpcs/comment.rs` translates
Comment.php tokenizeString/processLine/collectWhitespace under the same BSD terms.
The unchanged SingleLineDocBlockTest.inc source is retained as hex with its pinned
path/hash in fixtures/tokenizer/docblock-cases.json; scoped token fields are checked,
without claiming complete upstream PHPUnit acceptance.
General token/scope/annotation mapping remains incomplete.

The first serial native engine translates the pinned
`Generic/Sniffs/Files/LineEndingsSniff.php`, mixed-line-ending handling in File,
JSON reporting and default ExitCode calculation. The two unchanged upstream rule
fixtures are retained as hex with source hashes in `fixtures/engine/line-endings.json`;
their scoped native reports now pass; complete rule/PHPUnit acceptance remains open. These portions and
fixtures use the same retained PHPCS BSD-3-Clause notice. No PHP class executes
in native analysis; the trusted oracle helper executes pinned upstream classes.

PHPCS and PHPCBF are developed by PHPCSStandards and contributors, with earlier
copyright held by Squiz Pty Ltd. The pinned reference is PHPCS 4.0.4 at
`bbdc3d0532623e21838b7041a4364383a8126f96`. Its complete BSD-3-Clause license
is preserved in [PHPCS-LICENSE.txt](compatibility/oracle/PHPCS-LICENSE.txt).
Generated inventory metadata and captured oracle output derive from this source.
The seven bundled `src/Standards/*/ruleset.xml` files are retained unchanged under
`crates/cli/data/standards`, with their BSD-3-Clause license and a pin/hash manifest.
They provide development XML metadata, not native sniff implementations.
The initial native argument handling and help renderer port portions of
`src/Config.php` and `src/Util/Help.php`. The XML directive/mode model follows
`src/Ruleset.php`, including its mode predicate and array declaration test.
Whole-standard filesystem lookup follows `src/Util/Standards.php`.
Reference selection, sniff-directory enumeration and typed rule property
declarations, diagnostic overrides, rule exclusions, raw pattern settings and
conditional XML file defaults port portions of `src/Ruleset.php`,
including processRuleset, processRule and getRealPropertyValue.
Deferred pre-registration configuration diagnostics follow Ruleset traversal and
`src/Util/MessageCollector.php` error ordering/prefixing. That collector retains
Copyright 2025 PHPCSStandards and contributors, under the same BSD-3-Clause license.
Supported argument settings, input-target selection and coercions port portions
of `src/Config.php`, including processFilePath and file-list/stdin-path handling.
Embedded help definitions and CLI output
snapshots are exported from that same pinned release. The source copyright
notices for these portions are retained here:

Copyright (c) 2006-2023 Squiz Pty Ltd (ABN 77 084 670 600)
Copyright (c) 2023, PHPCSStandards and contributors

The isolated oracle uses PHPUnit and related development packages under
BSD-3-Clause or MIT licenses, and Bashunit 0.53.0 under MIT. Dependencies are
downloaded into the ignored `.upstream/` directory rather than redistributed.
The pinned Composer container includes its own PHP and operating system packages.

Rust tooling dependencies and their license expressions are recorded in
[dependency-licenses.json](compatibility/oracle/dependency-licenses.json).
These cover native CLI metadata, XML input parsing (quick-xml under MIT), and
development tooling. Packaging,
complete distribution notices, and an SBOM remain future release work.

Standard-option selection in `crates/config/src/discovery/options.rs` translates
PHP_CodeSniffer `Config::__set` and `processLongArgument` standard handling from
the same pinned BSD-3-Clause source. Installed-name enumeration is supplied as
context and is not translated in this module.

Installed-standard name enumeration in `crates/config/src/ruleset/standards.rs`
translates `Standards::getInstalledStandards` from the pinned PHPCS source.
`crates/config/src/ruleset/standards/natural.rs` is an altered Rust translation of
PHP 8.5.12's case-sensitive `strnatcmp` algorithm, originally copyright (C) 2000
Martin Pool and modified for PHP by Andrei Zmievski. Its permissive license notice
is retained in [NATURAL-ORDER-LICENSE.txt](compatibility/oracle/NATURAL-ORDER-LICENSE.txt).

Unix constructor-time stdin capture in `crates/config/src/ruleset/settings/input.rs`
translates the pinned `Config::__construct` content-selection behavior. Readiness
uses rustix 1.1.4, already present in the reviewed locked dependency inventory and
now a direct Unix dependency with its event feature. No new registry version was
introduced; license expressions and checksum reviews remain in
[dependency-licenses.json](compatibility/oracle/dependency-licenses.json).

Literal persistent configuration data in `crates/config/src/persistent.rs` follows
the pinned Config string-valued array updates and `setConfigData` writer wrapper.
It preserves var_export's emitted byte format without invoking PHP. The safe
literal parser is original and deliberately rejects executable PHP syntax.

Native persistent commands in `crates/cli/src/configuration.rs` translate the
pinned Config command output, file selection and prepareConfigDataForDisplay
behavior. Test installations contain unchanged disposable copies of Config.php;
the original upstream checkout remains read-only.

Restored modeled settings and runtime protection translate the same pinned
Config::restoreDefaults, runtime-set dispatch and setConfigData protection rules.
Native informational presentation now consumes supported literal configuration;
configuration PHP is never included or executed.

Standard/report/encoding selection in the shared settings model follows the
pinned Config setters, restored defaults and processLongArgument ordering. Raw
installed-path entry resolution shares the existing pinned Standards algorithm.
No report implementation or selected standard PHP is loaded natively.

XML report/encoding argument admission uses the same translated Ruleset argument
selection and Config application behavior. Differential cases cover the pinned
Ruleset::processRuleset ordering and Config report/encoding precedence; no report
class or sniff implementation is loaded or executed by native planning.

Runtime-protected XML configuration follows pinned Ruleset::processRuleset depth
selection and Config::setConfigData protection. The planner carries the existing
Runtime data model through includes and returns effective values separately from
source declarations. No upstream PHP is executed in native planning.

Deferred XML standard selection follows pinned Ruleset argument application,
Config's standards setter and Standards::getInstalledStandards. Installed-path
context is captured after includes, then enumerated with each Config call's cwd.
The existing translated name ordering/casing code is shared with CLI selection.

Supported startup construction composes the translated Config::restoreDefaults,
setCommandLineValues/runtime-set ordering and constructor project discovery before
its input phase. Existing standard enumeration and settings helpers are shared;
PHP configuration, selected XML and sniff code are never evaluated natively.

Ordered selected ruleset loading follows pinned Runner standard validation,
Standards::isInstalledStandard/getInstalledStandardPath, and Ruleset constructor
path resolution/name concatenation/processRuleset sequencing. The oracle uses the
real constructor with a trusted interception immediately before registerSniffs;
native loading never registers autoload paths, loads sniff PHP or executes rules.

Sniff-selection parsing and diagnostics translate pinned Config::parseSniffCodes
and processLongArgument behavior. Pre-registration selection metadata follows the
Ruleset constructor's initial snapshot, cache clearing and lowercase class-key
mapping. This models restrictions/exclusions without loading or executing PHP
sniffs. The existing upstream BSD-3-Clause attribution applies to these translations.

Passive ignore/basepath/suffix/annotation settings translate pinned Config's
processLongArgument branches and Ruleset's deferred argument application. The
ignore-list splitter follows the actual PCRE lookbehinds, including long backslash
runs. These translations store configuration only and retain the existing upstream
BSD-3-Clause attribution; native regex/annotation/report/fixer execution is pending.

Report destination metadata follows pinned Config::processLongArgument,
Config::__set report timing, and Ruleset's deferred argument application. Default
and named output paths retain distinct resolution behavior; report array merges
follow PHP string-key replacement and integer reindexing. The existing upstream
BSD-3-Clause attribution applies. Native settings never load PHP reports or write
report output files.

Terminal-prefix sequencing follows pinned Config::setCommandLineValues,
processShortArgument/processLongArgument and processUnknownArgument. Native command
prefixes reuse the translated Settings implementation, preserving immediate exits
inside short clusters and validation before config writes. No PHP is invoked by
native terminal requests; existing upstream BSD-3-Clause attribution applies.

Installed-standard command display translates pinned Config::processShortArgument
and Standards::prepareInstalledStandardsForDisplay, reusing the existing translated
catalog traversal and natural ordering. New oracle cases copy unchanged pinned
Config.php and Standards.php into disposable installations so original dirname-based
catalog roots are equivalent on both sides. No PHP is loaded by native listing;
the existing upstream BSD-3-Clause attribution applies.

Generator-option metadata translates pinned Config::VALID_GENERATORS and the
processLongArgument generator branch, including canonical names, first-value
protection, diagnostics and PHPCBF unknown-option behavior. Existing upstream
BSD-3-Clause attribution applies; native generator classes/output are not ported
by this selection implementation.

Interactive/explain request metadata translates pinned Config::restoreDefaults and
processShortArgument a/e branches, using existing Ruleset argument ordering. These
are Config-phase flags; PHPCBF clears them later in Runner. The existing upstream
BSD-3-Clause attribution applies. Native interactive/explain execution is not
implemented by this metadata support.

Filter selection metadata translates pinned Config::processLongArgument and
restoreDefaults behavior using existing Ruleset argument ordering. Actual filter
class/path resolution is a later FileList operation and is not implemented by this
selection support. The existing upstream BSD-3-Clause attribution applies.

Bootstrap path metadata translates pinned Config::processLongArgument,
restoreDefaults and Common::realpath behavior with existing Ruleset argument
ordering. It does not implement Runner's PHP include loop. Existing upstream
BSD-3-Clause attribution applies; native bootstrap execution remains prohibited.

Selected-standard CLI diagnostics translate pinned Runner::init's validation
failure and reuse Standards::prepareInstalledStandardsForDisplay formatting.
The existing PHPCS BSD-3-Clause notices and license apply to this translation.
Differential fixtures use unchanged Config.php and Standards.php copies and stop
before XML parsing, PHP registration or analysis.

Document-start XML CLI formatting follows pinned Ruleset::processRuleset and
Runner::init. Mapped libxml message/position behavior is independently observed
through unchanged PHPCS processes; the duplicate-checking translation is
attributed below.
The existing PHPCS BSD-3-Clause notices apply to the CLI formatting translation.

Ordered XML tag diagnostic formatting follows pinned Ruleset::processRuleset and
Runner routing. Libxml recovery messages and positions are independently observed
through unchanged PHPCS processes. The implementation uses the existing quick-xml
dependency and attributes its duplicate-checking translation below. Existing
PHPCS notices apply to translated formatting behavior.

XML lexical/attribute diagnostic formatting follows pinned Ruleset::processRuleset
and Runner routing. Cascades, entity-reference errors, declaration messages and
CDATA recovery are independently observed from pinned libxml through unchanged
PHPCS processes. No libxml runtime dependency is linked; duplicate-checking
attribution follows below. Existing PHPCS notices apply to translated CLI
formatting behavior.

XML namespace metadata follows independently observed SimpleXML attribute/child
views and pinned Ruleset configuration traversal. Qualified metadata retains its
source without invoking a schema or namespace handler. No libxml runtime
dependency is linked; existing PHPCS notices apply to the translated traversal.


Expanded-name XML attribute duplicate classification and relative namespace URI
warning selection in
`crates/config/src/ruleset/xml/diagnostics/namespaces.rs` is an altered Rust
translation of libxml2 2.13.9 `parser.c` attribute checks in `xmlParseStartTag2`.
The oracle image reports `LIBXML_DOTTED_VERSION` 2.13.9. This includes the
conditional second QName scan after multiple namespace alias errors and the
default-versus-pedantic prefixed relative-URI warning distinction. The code
uses safe Rust collections and does not link or invoke libxml at runtime.

Copyright (C) 1998-2012 Daniel Veillard. All Rights Reserved.

The complete MIT permission/disclaimer notice is retained in
[LIBXML2-LICENSE.txt](compatibility/oracle/LIBXML2-LICENSE.txt).
Source and notice digests are recorded in
[dependency-licenses.json](compatibility/oracle/dependency-licenses.json).

Project source probes download unchanged Drupal and WordPress files declared
GPL-2.0-or-later and Symfony and Laravel files declared MIT. Their fixed repository
commits, source/license paths and digests are recorded in
`fixtures/projects/sources.json`. Original source headers and full pinned license
files remain together in the ignored source cache and CI artifacts. The repository
tracks provenance and observations; project source code is not linked into the
native implementation or executed by the probes.
