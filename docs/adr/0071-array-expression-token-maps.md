# ADR 0071: Preserve lexical and mapped array identities

Status: Accepted within the integration-first plan, 2026-12-20

## Decision

Keep Mago as the raw lexer and extend the PHPCS adapter with long/short array
expressions, key/value arrows, boolean/null literals and square-bracket access.
Long arrays own parenthesis pairs; square brackets preserve exact bracket links.
The lexical PHPCS stage uses square-bracket identities even when the mapped
additional pass retokenizes them to short arrays. Retain an optional original
lexical identity on mapped tokens, rather than deriving both stages from the
mapped scalar. Preserve field insertion order, spans and source bytes separately.

Translate PHP.php's reverse additional pass over the admitted token contexts.
Reverse order matters when a short-array literal is dereferenced: its closing
bracket has not been retokenized when the following access is classified. Empty
comments/docblocks are skipped as upstream requires. Existing class/function
scope and nested-parenthesis fields remain intact. Add a 64-entry square stack
and validate mixed delimiter order so malformed nesting fails atomically.

Admit array expressions and access only. Destructuring, unpacking, references,
array casts/types, unported operators and contextual keyword names remain explicit
errors. Class members and general signatures remain separate dependencies; adding
an array expression does not admit typed properties or method parameters. The
flat API remains unchanged. Native analysis executes no array/call/project code.

## Evidence and remaining work

Twenty original source cases establish actual pinned PHPCS lexical/mapped fields
before implementation. Both PHPCS and PHPCBF tokenizer modes compare all fields:
40 comparisons over 410 reference tokens. Cases include long/short/empty/nested
arrays, keys, trailing commas, variable/property/string/constant/call/literal
access, comments/docblocks, CRLF/tabs, boolean/null values and method scopes.
Upstream ShortArray and CreateTokenMapArrayParentheses regression tests informed
the cases; their full source fixtures are not claimed as passing. A normal quiet
JSON CLI case verifies arrays through XML and the existing LineEndings rule.
Malformed nesting, depth limits, unsupported contexts and later CLI failures have
explicit tests retaining no-partial-output assertions.

The unchanged Laravel Macroable source advances from a square bracket to a
ColonColon token. This is only its first lexical/adaptation blocker, not proof
that the complete trait/member/signature path works. Other first blockers remain
array type syntax, const, global, two if statements and require_once. The sample
still has one matching silence control and seven explicit rejections. Only one
native rejection receipt changes; source/license bytes, raw Mago counts and PHP
reports stay unchanged. Rejections never count as passing native reports.

Next prioritize member and signature metadata, including array types, then the
remaining control-flow/global/require_once contexts against unchanged probes.
M1/M2, complete grammar/auxiliary state, annotations, rule/PHPUnit/fixing and
ecosystem acceptance remain open. No pin/dependency changes or benchmark claim.
Exact commands/captures are recorded in compatibility/baselines/php-array-maps.json.
