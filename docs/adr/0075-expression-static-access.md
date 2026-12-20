# ADR 0075: Adapt arithmetic, coalescing and ordinary static access

Status: Accepted within the integration-first plan, 2026-12-20

Keep Mago as raw lexer. Add pinned PHPCS identities for arithmetic, unary signs,
null coalescing and ordinary scope-resolution access. Preserve self/parent/static
identities, context-sensitive member-name field order and ::class as T_STRING
rather than a class scope. Static access is distinguished from static declaration
modifiers. No arithmetic, coalescing, method/property lookup or source executes.

Admit ordinary/qualified/self/parent/static/variable classes and ordinary or
variable members. Dynamic braces, parenthesized class expressions, contextual
keyword members (except ::class), assignment operators, bitwise expressions and
broader constant-expression defaults remain explicit gaps. Existing default,
type, flat-adapter, resource and atomic-output boundaries are unchanged.

Eighteen source cases compare all lexical/mapped fields in PHPCS and PHPCBF modes:
36 comparisons over 401 tokens. Actual pinned observations precede the initial
native rejection. Cases cover arithmetic/signs/power, coalescing, static methods,
properties/constants/class names, qualified/self/parent/late-static/variable class
contexts, comments and CRLF/tabs. A real quiet JSON CLI regression verifies the
same path through XML/LineEndings. Boundary tests reject unported access/default
forms instead of reporting plausible but incomplete token metadata.

Four unchanged probes advance: Drupal multiplication to FloatCast, Symfony
coalescing to Throw, Symfony strings and Laravel Macroable static access to New.
Remaining first blockers are FloatCast1, Throw1, New3, Global1 and RequireOnce1.
The sample still has one matching silence control and seven explicit gaps; source/
license bytes, raw counts and PHP reports are unchanged. Only four native receipts
change. These first blockers do not establish full-file or ecosystem acceptance.

Next prioritize construction/throw and casts, followed by global/require_once and
remaining grammar using unchanged probes. M1/M2, complete grammar/auxiliary state,
annotations/rule/PHPUnit/fixing/ecosystem gates remain open. No pin/dependency or
benchmark claim. Evidence: compatibility/baselines/php-expression-maps.json.
