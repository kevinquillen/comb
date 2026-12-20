# ADR 0074: Adapt braced conditional scopes

Status: Accepted within the integration-first plan, 2026-12-20

Keep Mago as raw lexer. Add PHPCS identities and owner/scope/level/condition fields
for braced if/elseif/else, plus the observed logical negation, boolean and comparison
tokens. Parenthesis and curly relationships reuse the existing bounded maps.
Branches must follow a completed braced if/elseif; orphan/double else and unrelated
closers fail explicitly. Predicates must be nonempty and bodies must be curly scopes.
No condition, branch or source declaration executes during native analysis.

Unbraced and alternate syntax, separate `else if` spelling, other control structures,
ternaries and operators outside the admitted profile remain explicit gaps. This
is token adaptation rather than PHP validity checking. Existing flat admission,
resource limits, original-byte retention and no-partial-output guarantees remain.
No pin, raw-lexer or dependency change.

Sixteen source cases establish every lexical/mapped field before implementation.
Both PHPCS and PHPCBF modes compare exactly: 32 comparisons over 508 tokens.
Cases cover branch chains, nested scopes, declarations in predicates' bodies,
comparisons/boolean operators, methods, arrays, comments and CRLF/tabs. The real
quiet JSON CLI adds a matching conditional source and atomic-failure regressions.
Malformed/orphan/unported forms retain explicit tests. Full alternate/shared-closer
and upstream PHPUnit acceptance are not implied by this braced profile.

Four unchanged probes advance beyond If: Drupal Bytes to Asterisk, Symfony
ParameterBag to QuestionQuestion, Symfony strings to ColonColon and Laravel
helpers to New. Remaining first blockers are Asterisk1, QuestionQuestion1,
ColonColon2, New1, Global1 and RequireOnce1. These are first adaptation blockers,
not full-file support. The sample still has one matching silence control and seven
explicit gaps. Source/license bytes, raw Mago counts and all PHP reports remain
unchanged; only four native rejection receipts change. Rejections are never
counted as passing native reports, and mixed batches emit no partial JSON.

Next prioritize expression operators/static access and the remaining new/global/
require_once contexts using unchanged probes. Full grammar/control flow/auxiliary
state/annotations/rule/PHPUnit/fixing/ecosystem and M1/M2 gates remain open.
No benchmark claim. Exact evidence: compatibility/baselines/php-conditional-maps.json.
