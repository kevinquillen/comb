# ADR 0080: Adapt bounded braced foreach scopes

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Adapt foreach/break/continue identities and reuse
established PHPCS parenthesis, scope, condition and level maps for braced foreach.
Admit one nonempty source expression followed by as and an ordinary value variable,
optional ordinary key variable and optional reference value. No iterable, binding,
loop, break or continue executes. This is bounded token adaptation, not PHP evaluation.

Validate headers before admitting their body scopes. Unbraced/alternate iteration,
destructuring, list/dynamic/member/index targets, reference keys, missing/duplicate
as, incomplete separators/delimiters and other loop kinds fail explicitly. The
as scalar guard also rejects unported contextual keyword names rather than assigning
a misleading alias identity. Existing type/default/flat/resource/no-partial-output
boundaries remain in force; depth64 is admitted and depth65 rejects atomically.

Nineteen sources (566 reference tokens) cover value/key/reference headers, literal/
long-array/call/member/coalescing sources, empty bodies, nested loops/conditions,
break/continue levels, named functions/methods, comments/docblocks and CRLF/tabs.
Read pinned PHP foreach scope configuration, base map code, CreateTokenMapParentheses
and DoubleArrow tests. Actual PHP captures precede implementation; the initial
native test rejects foreach at byte6. Both PHPCS and PHPCBF modes compare all
lexical/mapped fields:38 comparisons. A real quiet JSON CLI regression covers
XML/rule/report integration. Boundary tests keep unsupported target/header forms
and resource limits explicit.

Three unchanged probes advance: Symfony ParameterBag Foreach1597 to Unset2749,
Laravel helpers Foreach1281 to Unset2161 and Macroable Foreach970 to Isset1343.
Only these native rejection contexts/positions and stderr hashes change. Source/
license bytes, raw kinds and PHP reports remain unchanged. One tiny control report
matches; seven files still explicitly reject. First blockers are Empty, Function,
Isset, Pipe, Question and Unset twice. Raw lexical blockers can mask later mapping/
type failures; no earlier compound/reference declaration acceptance is inferred.

Local gates pass:356 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-iteration-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotations/rules/PHPUnit/fixing/ecosystem gates
remain open. No dependency/pin change, source mutation or benchmark claim. Next
prioritize empty/isset/unset because four probes first hit them, then compound/
reference declarations, closures and ternaries using the unchanged source sample.
