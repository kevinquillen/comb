# ADR 0079: Adapt ordinary operators and expression references

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Adapt ordinary instanceof, coalescing/arithmetic/
concatenation/bitwise/shift assignments, bitwise/shift/spaceship operators,
keyword logical operators and increment/decrement to PHPCS identities. Preserve
ampersand's code/type/content field order separately from character operators'
type/code/content order. No operands or references execute or create bindings.

Expression references in assignments and long/short arrays retain the tested
PHPCS fields. Earlier array/operator rejection cases for these newly admitted
forms move into actual positive differential coverage. Destructuring, unpacking,
compound/reference signatures, pipe expressions, contextual keyword names and
operator defaults remain explicit gaps. Type/default guards still reject bitwise
tokens in unported declaration contexts instead of emitting misleading type maps.
Flat admission, resource and no-partial-output limits remain in force.

Twenty-three sources (439 reference tokens) cover assignments/operator families,
qualified/self/variable instanceof, expression references/arrays, named scopes,
braced conditions, comments/case and CRLF/tabs. A malformed logical-assignment
case retains PHP's separate boolean/equal tokens; this is token adaptation, not a
complete PHP syntax validator. Actual PHP captures precede implementation; the
initial native regression rejects instanceof at byte18. Both PHPCS and PHPCBF
modes compare every lexical/mapped field:46 comparisons. A real quiet JSON CLI
case exercises XML/rule/report integration, without PHP on native PATH.

Four unchanged probes advance: WordPress scripts Instanceof355 to Empty2558,
Symfony strings QuestionQuestionEqual737 to Question788, Laravel helpers
Ampersand748 to Foreach1281 and Macroable Pipe917 to Foreach970. Only those native
rejection contexts/positions and stderr hashes change. Sources/licenses, raw kinds
and actual PHP reports are unchanged. One tiny control still matches and seven
files explicitly reject. First blockers are Empty, Function, Question, Pipe and
Foreach three times. Raw lexical blockers can precede later mapping admission,
so this does not establish support for earlier type/reference declarations.

Local gates pass:354 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-operator-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotations/rules/PHPUnit/fixing/ecosystem gates
remain open. No dependency/pin change, source mutation or benchmark claim. Continue
compound/reference declarations, braced iteration, closures and observed language
construct/ternary gaps using the unchanged probes.
