# ADR 0070: Adapt named class and trait scopes to PHPCS tokens

Status: Accepted within the integration-first plan, 2026-12-20

## Decision

Keep pinned Mago as the lossless raw PHP lexer. Extend the separate PHPCS adapter
with named class/trait identities, class inheritance headers and simple methods
with empty parameter lists. Preserve actual PHP token codes, key insertion order,
bracket/scope relationships, levels and ordered conditions. Scope stacks now use
the declaring token's code instead of assuming every scope is a function.
Namespace-relative base/interface names remain one T_NAME_RELATIVE token; they do
not create namespace scopes. This follows the pinned Tokenizer namespace-operator
regression and PHP.php scope definitions.

Admit ordinary identifier declaration/method names, optional class modifiers,
extends and comma-separated implements names, and verified method modifier
contexts. Class bodies admit only the supported methods and comments. Properties,
constants, trait composition/adaptation, interfaces/enums, anonymous classes,
keyword method names, abstract method semicolons and general signatures remain
positioned unsupported errors. These are admission guards, not a PHP validity
checker. The original flat API keeps its scope. Existing 64-entry active map stacks
and 100000 snapshot/closed-docblock limits remain in force, with no partial tokens
or report on failure. Native analysis does not execute declarations or imports.

## Evidence and remaining work

Sixteen independent source cases establish actual pinned lexical and full PHPCS
fields before native changes. Initial native regression rejects class at byte 6.
Both PHPCS and PHPCBF tokenizer modes compare every supported field, including
comment/parenthesis/scope insertion order and class/trait/function conditions.
Cases include empty and modified declarations, inheritance, namespace-relative
names, nested function/class scopes, method visibility/static/final modifiers,
docblocks, comments, CRLF/tabs and Unicode. A normal quiet JSON CLI case exercises
class/trait scopes through shared XML and the existing LineEndings rule. Boundary
tests cover malformed headers, unsupported members/modifiers and mixed-scope depth.
Older atomic-failure tests now use unsupported interfaces instead of supported
empty classes; their exit/output assertions are unchanged.

Three unchanged project sources advance past former class/trait blockers: Drupal
Bytes reaches const, Symfony ParameterBag reaches array syntax and Laravel
Macroable reaches a square bracket. These are only first lexical/adaptation
blockers, not a full account of later member/signature dependencies. The sample
still has one matching silence control and seven explicit rejections; none of
those rejections count as passing native reports. All source/license bytes, raw
Mago counts and PHP reports stay unchanged; only three native rejection receipts
change. A completed control followed by unsupported inputs still emits no partial
JSON. No framework standard or application executes.

Next priorities are array/member and signature dependencies and the remaining
control-flow/global/require_once contexts, guided by unchanged project probes.
M1/M2, full grammar/auxiliary state, annotations, complete rule/PHPUnit/fixing and
ecosystem acceptance remain open. No pin/dependency changes or benchmark claim.
Exact commands and captures are in compatibility/baselines/php-class-trait-maps.json.
