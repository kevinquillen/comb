# ADR 0076: Adapt named construction and throw token fields

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as the raw lexer. Adapt PHPCS T_NEW/T_THROW identities and
preserved identifier field order after new. Named/qualified/relative constructor
targets, self/parent/static and constructors with or without parentheses retain
actual PHPCS fields. Constructor parentheses use the ordinary call maps rather
than inventing a new owner. Late-static construction is distinguished from static
declaration modifiers. No constructor, exception or source expression executes.

Anonymous classes, dynamic/variable/parenthesized class expressions, contextual
keyword class names, class-constant constructor targets and constructor defaults
remain explicit gaps. Existing flat API, type/default limits, resource bounds and
no-partial-output behavior remain in force. This adapts tokens, not PHP evaluation
or a complete PHP syntax validator.

Fifteen independent sources (328 reference tokens) cover named/qualified/relative/
self/parent/static classes, nested arguments/arrays, throw/coalescing, conditions,
parenthesized/direct dereferencing, comments and CRLF/tabs. Actual oracle captures
precede implementation; the initial native regression rejected new at byte 11.
Both PHPCS and PHPCBF modes pass 30 exact lexical/mapped field comparisons. A real
quiet JSON CLI case exercises the same path through XML and LineEndings. Boundary
tests keep unsupported construction/default contexts explicit.

Four unchanged source probes advance: Symfony ParameterBag from Throw to Foreach,
Symfony strings from New to QuestionQuestionEqual, Laravel helpers from New to
Ampersand and Macroable from New to Pipe. Only these native rejection positions/
contexts and stderr hashes change. Source/license bytes, raw kinds and PHP reports
are unchanged. One tiny control report matches; seven files remain explicit gaps.
These first blockers do not establish complete file or ecosystem compatibility.

Local gates: 348 unit/integration tests and 24 doctests, formatting, Clippy and
Rustdoc with denied warnings, final workspace build, focused differential suites,
inventory/coverage and status freshness. Full parity remains BLOCKED. M1/M2,
complete grammar/auxiliary/annotation/rule/PHPUnit/fixing/ecosystem gates remain
open. No dependency/pin change or benchmark claim. Evidence:
compatibility/baselines/php-construction-maps.json. Continue casts next, then
require_once/global and the observed assignment/type/control gaps.
