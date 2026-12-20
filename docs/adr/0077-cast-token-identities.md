# ADR 0077: Adapt current and legacy PHP cast tokens

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Adapt current and legacy cast kinds to actual
PHPCS identities and field order, including custom T_BINARY_CAST and native
T_VOID_CAST. The pinned PHP8.5 tokenizer still emits real/unset cast tokens even
though their evaluation is no longer supported. Native analysis never evaluates
casts or source expressions. Constructor/default/type boundaries remain in force.

Mago accepts broader cast whitespace than PHP. Validate original cast spelling,
allowing only spaces/tabs around an uninterrupted type name. Newline/interletter
forms fail explicitly pending faithful splitting. Binary-prefixed strings remain
unsupported. Ordinary tested non-cast parentheses keep their maps. PHP emits
T_BAD_CHARACTER for vertical tab/form-feed outside strings/comments; reject those
raw whitespace bytes explicitly rather than reporting them as T_WHITESPACE.

The oracle also shows that tabs inside cast tokens are not expanded. Restrict
position-map tab replacement to the admitted members of Tokenizer.php's
TOKENS_WITH_TABS list. Cast tabs retain their bytes, lack orig_content and count
as one column, while surrounding whitespace still expands. Full lexical/mapped
field comparisons verify field presence/order, spans, lengths and later columns.

Twenty-one sources (289 reference tokens) cover every current/legacy cast
spelling, aliases/case/spacing, tabs/CRLF, chained casts, arrays/functions/braced
conditions and ordinary non-cast parentheses. Actual PHP observations precede
implementation; the initial native test rejects the first cast at byte 11. Both
PHPCS and PHPCBF modes compare all fields: 42 comparisons. Boundary captures
independently establish the differing lexical behavior; boundary regressions
require explicit errors. A real quiet JSON CLI regression exercises XML/rule/report
integration, without PHP on native PATH.

Drupal Bytes advances from FloatCast at byte1845 to Pipe at byte3084. Only its
native rejection and stderr receipt change; source/license bytes, raw kinds and
PHP reports remain unchanged. The project sample retains one tiny matching
control and seven explicit gaps. First blockers are Foreach, QuestionQuestionEqual,
Ampersand, Pipe twice, Global and RequireOnce. No full-file/ecosystem claim.

Local gates pass:350 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-cast-maps.json. Full parity remains BLOCKED;
M1/M2, grammar/auxiliary/annotation/rule/PHPUnit/fixing/ecosystem acceptance stays
open. No dependency/pin change, source mutation or performance claim. Continue
global/require_once and observed type/assignment/control gaps after green merge.
