# ADR 0081: Adapt empty, isset and unset parenthesis owners

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Adapt empty/isset/unset identities and shared PHPCS
parenthesis owner/nesting fields. These constructs do not introduce body scopes or
new condition levels. Require parentheses and a nonempty argument list within the
admitted expression profile. No operand is evaluated, variable tested or binding
removed. Qualified ordinary names stay ordinary call tokens without construct owners.

Missing/empty/incomplete arguments, unsupported contextual names/defaults and other
constructs remain explicit gaps. Legacy (unset) casts remain distinct cast tokens
without parenthesis-owner maps. Existing type/default/flat/resource/atomic-output
boundaries remain in force. Depth64 is admitted and depth65 rejects atomically.
This adapts PHPCS token metadata, not full PHP syntax or evaluation semantics.

Twenty sources (439 reference tokens) cover each construct, multiple arguments,
array/property access, nested calls/constructs, expressions, named scopes, braced
conditions/iteration, case/comments/CRLF/tabs, legacy casts and qualified-name
controls. Read pinned PARENTHESIS_OPENERS/base map code and the actual
CreateTokenMapParentheses tests. Actual PHP captures precede implementation; the
initial native test rejects empty at byte11. Both PHPCS and PHPCBF modes compare
all lexical/mapped fields:40 comparisons. A real quiet JSON CLI regression covers
XML/rule/report integration. Boundary/resource tests retain explicit errors.

Four unchanged probes advance: WordPress scripts Empty2558 to DoubleQuote14929,
Symfony ParameterBag Unset2749 to Try5877, Laravel helpers Unset2161 to Match2780
and Macroable Isset1343 to DotDotDot2183. Only their native rejection positions/
contexts and stderr hashes change. Sources/licenses, raw kinds and PHP reports
remain unchanged. One tiny control matches; seven files explicitly reject. First
blockers are DoubleQuote, Function, Match, Pipe, Question, Try and DotDotDot. Raw
lexical blockers can mask earlier mapping/type errors; large byte advances are
not full-file acceptance or ecosystem parity.

Local gates pass:358 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-construct-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotations/rules/PHPUnit/fixing/ecosystem gates
remain open. No dependency/pin change, source mutation or benchmark claim. Next
prioritize compound declarations for the Drupal Bytes mapping blocker, followed
by closures/ternaries and observed interpolation/exception/match/variadic gaps.
