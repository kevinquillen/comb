# ADR 0073: Adapt ordinary named signatures and nullable type fields

Status: Accepted within the integration-first plan, 2026-12-20

Extend the PHPCS adapter over unchanged Mago lexing with ordinary named parameters,
single/nullable types, admitted defaults, trailing commas, simple return types and
return statements. Nullable property types share the same bounded type admission.
Keep exact existing owner, nested-parenthesis, scope, level and condition fields.
No declarations, defaults, returns or project code execute during analysis.

PHPCS nullable marker insertion order differs between parameters/properties and
return types. Preserve content-first and code-first forms as observed, rather than
normalizing key order. Colon and question markers must be consumed by an admitted
type/signature context; stray labels or ternary syntax fail explicitly. Signature
and member defaults reuse the existing nonexecuting literal/array token profile.

Compound/DNF/literal/contextual keyword types, references, variadics, promotion,
anonymous functions, abstract/interface method semicolons and more general syntax
remain explicit gaps. The flat API and existing resource/no-partial-output guards
remain unchanged. This is token adaptation, not PHP semantic/type checking.

Eighteen source cases compare all lexical/mapped fields in both PHPCS and PHPCBF
modes: 36 comparisons over 520 tokens. Actual pinned observations precede the
initial failing native test. Cases cover ordinary/untyped/qualified/array/nullable
types, defaults, nested functions, methods, nullable properties, comments, CRLF/
tabs, trailing commas and return statements. A normal quiet JSON CLI regression
and malformed/unsupported signature tests retain atomic failure assertions.

Two unchanged project probes advance from Colon/Question to If. The eight-file
sample still has one matching silence control and seven explicit rejections:
four If, one ColonColon, one Global and one RequireOnce. These are first adaptation
blockers, not whole-file grammar or ecosystem acceptance. Only two native receipts
change; source/license bytes, raw Mago counts and all PHP reports are unchanged.

Refresh older focused-profile limit descriptions to reference later member/
signature additions, so historical profile bounds do not falsely describe current
native behavior. Retain their comparison counts/evidence and incomplete gates.
Next prioritize control flow, followed by static access/global/require_once and
remaining type/signature forms against unchanged probes. M1/M2, full grammar/
auxiliary state/annotations/rule/PHPUnit/fixing/ecosystem gates remain open.
No benchmark, pin or dependency change. Evidence: compatibility/baselines/php-signature-maps.json.
