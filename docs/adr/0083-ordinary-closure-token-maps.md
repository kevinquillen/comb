# ADR 0083: Adapt ordinary anonymous and static closure maps

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Ordinary anonymous/static closures reuse the verified
signature, parenthesis and scope maps. Preserve lexical T_FUNCTION310 and its field
order; mapped tokens become T_CLOSURE with PHPCS_T_CLOSURE and containing-condition
codes reflect that identity. Identify anonymous function parentheses separately
from named declarations, then retokenize before assigning final condition values.
Static closure prefixes are distinguished from modifiers, static access and type
atoms. No closure, default, source expression or included path executes.

Capture lists, reference/variadic closure signatures, arrow functions, anonymous
classes and broader defaults remain explicit gaps. Tighten function/static scalar
guards for unsupported contextual keyword names so malformed member-call shapes
cannot acquire misleading closure metadata. Existing flat/type/resource/atomic-
output limits remain. Depth64 passes; depth65 rejects without a partial stream.

Twenty-four sources (708 reference tokens) cover assigned/static closures, entry-
file shape, ordinary/typed/default/trailing-comma parameters, compound returns,
class methods, nested closures/named functions, calls/immediate invocation/arrays,
conditions/iteration, namespace/imports, comments/docblocks and CRLF/tabs. A standalone
token control retains PHP's behavior without implying syntax validation. Actual
PHP captures precede implementation; the initial native test rejects function at
byte11. Both PHPCS and PHPCBF modes compare all lexical/mapped fields:48 comparisons.
A real quiet JSON CLI case covers XML/rule/report integration; unsupported
captures replace earlier rejection cases for newly admitted anonymous functions.

The unchanged Drupal12 entry file now matches its complete LineEndings JSON report,
exit1 and empty stderr. No application/bootstrap is loaded: includes/constructors/
closures remain source data. Only its reviewed native status/exit/stderr changes;
original source/license bytes, raw kinds, PHP report hash/totals and other receipts
remain unchanged. Both selected Drupal files and the WordPress silence control
match, giving three report comparisons and five explicit gaps (DoubleQuote, Question,
Try, Match, DotDotDot). Mixed batches still reject with exit16 and no partial JSON.
These are individual-file/one-rule reports, not complete project or framework parity.

Bind project summary source/project/byte counts, native report/rejection counts and
blockers to the independent reviewed receipts in the existing regression test.
Observed red evidence catches stale report count2 versus actual3, then passes after
refreshing metadata from captures. This prevents summary counters drifting while
reference receipts advance. Keep current README tables and manifest limits aligned.

Local gates pass:362 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-closure-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotations/rules/PHPUnit/fixing/ecosystem gates
remain open. No dependency/pin change, source mutation or benchmark claim. Continue
ternaries and observed interpolation/exception/match/variadic gaps.
