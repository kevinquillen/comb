# ADR 0082: Adapt flat compound and contextual type tokens

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Admit flat unions/intersections in ordinary named
parameters, returns and properties, plus tested literal/contextual/callable atoms.
Record admitted type atoms/operators with the existing declaration markers, and
retokenize only those operators after declaration validation. Preserve original
lexical names/codes and field order: union stays type/code/content, intersection
stays code/type/content. Ordinary expression operators retain their identities.
Static type atoms are distinguished from declaration modifiers and static access.
No type name is resolved or source expression evaluated.

One operator family is admitted per compound type. DNF parentheses, mixed families,
nullable compounds, incomplete lists, reference/variadic declarations, promotion,
typed constants and broader initializer expressions remain explicit gaps. Callable
is admitted only in marked type positions. Existing flat/resource/atomic-output
boundaries remain. This adapts tokenizer metadata rather than PHP semantic validity;
global self/static return controls preserve the tokenizer's actual fields.

Twenty-six sources (644 reference tokens) cover unions/intersections in each
supported declaration position, null/boolean atoms, self/parent/static/callable,
qualified names, nullable controls, defaults/multiple properties, expression
operator controls and comments/CRLF/tabs. Read pinned processAdditional type
retokenization and TypeIntersection tests, including bitwise/reference controls.
Actual PHP captures precede implementation; the initial native test rejects the
first union at byte20. Both PHPCS and PHPCBF modes compare all lexical/mapped
fields:52 comparisons. Earlier rejection cases for newly admitted declarations
move to actual positive coverage; DNF/reference/malformed boundaries remain tested.
A real quiet JSON CLI case covers XML/rule/report integration.

The unchanged Drupal12 Bytes.php now completes native analysis. Its complete
LineEndings JSON bytes match pinned PHPCS with only the source-cache prefix
normalized, exit1 and empty stderr. The reviewed receipt changes only rejected-to-
compared status, exit16-to1 and stderr digest. Original source/license bytes, raw
kinds, PHP report hash/totals and all other receipts remain unchanged. The sample
now has two report matches (Bytes and WordPress silence control) and six explicit
gaps: Function, DoubleQuote, Question, Try, Match and DotDotDot. Batch processing
still rejects unsupported input with exit16 and no partial JSON. This source probe
compares one rule's report; it does not compare every tokenizer field for that file
or establish framework-standard/full-project parity.

Refresh the source-probe summary table, counts and current limits from reviewed
captures. Retained earlier profile scopes describe their original fixtures; later
type profiles extend admission without changing the earlier oracle observations.
Local gates pass:360 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-type-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotations/rules/PHPUnit/fixing/ecosystem gates
remain open. No dependency/pin change, source mutation or benchmark claim. Continue
closures next, then ternaries and observed interpolation/exception/match/variadic gaps.
