# ADR 0078: Adapt globals and loading/path token fields

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as the raw lexer. Adapt simple global declarations, include,
include_once, require, require_once, the eight tested magic constants and string
concatenation to pinned PHPCS identities. Preserve all lexical/mapped fields,
including ordinary parentheses around loading operands and nested call/array maps.
No global variable is bound, magic constant resolved or included file read. Source
and operands remain bytes; native execution never invokes PHP.

Admit semicolon-terminated lists of ordinary global variables with trivia. Dynamic
globals, missing variables/separators and incomplete declarations fail explicitly.
Loading expressions require a nonempty operand; dynamic paths are tokenized as
data without evaluation. Unsupported contextual keyword names, magic/concatenation
defaults, binary strings, __PROPERTY__ and other grammar remain explicit gaps.
Existing type/default/resource and no-partial-output guarantees remain in force.

Nineteen independent sources (349 reference tokens) cover global lists/comments,
functions/methods, all four include/require forms, parenthesized/nested operands,
path calls, magic constants/case, concatenation, braced conditions and CRLF/tabs.
A source naming the oracle's must-not-run marker remains inert. Actual PHP captures
precede the native regression, which initially rejects global at byte6. Both PHPCS
and PHPCBF modes compare every lexical/mapped field:38 comparisons. A real quiet
JSON CLI regression covers XML/rule/report integration without loading its path.
Boundary tests require explicit rejection instead of plausible partial metadata.

Two unchanged probes advance: Drupal entry from RequireOnce268 to Function320
(the static anonymous closure), and WordPress scripts from Global312 to Instanceof355.
Only their native rejection contexts/positions and stderr hashes change. Source/
license bytes, raw kinds and actual PHP reports remain unchanged. One tiny control
report matches and seven files remain explicit gaps. First blockers are Function,
Instanceof, Foreach, QuestionQuestionEqual, Ampersand and Pipe twice. No complete
file, project or ecosystem compatibility is inferred from these first blockers.

Local gates pass:352 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-loading-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotation/rule/PHPUnit/fixing/ecosystem gates stay
open. No dependency/pin change, source mutation or performance claim. Continue
observed operators, compound/reference types, closures and braced iteration.
