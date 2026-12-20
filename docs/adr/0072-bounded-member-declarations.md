# ADR 0072: Admit bounded property and class-constant declarations

Status: Accepted within the integration-first plan, 2026-12-20

Keep Mago as the raw lexer. Extend the PHPCS adapter with class/trait properties
using one simple type, untyped constants, modifiers, comma lists and admitted
literal/array defaults. Preserve contextual array-to-string and constant-name
identities, all field insertion order and existing class conditions. Defaults
are inspected as tokens; no initializer, class or project code executes.

Member admission validates declarations within completed class/trait boundaries.
A separate modifier check prevents property or method modifiers from being
accepted in unrelated contexts. Only the existing scalar/array/constant-name
default profile is admitted; variable/call/closure/operator defaults fail explicitly.
This is a bounded token profile, not a PHP syntax/type validity checker.

Compound/nullable types, hooks, promotion, typed constants, trait composition,
keyword names and general signatures remain explicit gaps. The flat adapter and
existing resource/no-partial-output guards remain unchanged. Global constants
are outside this slice. No pin or registry dependency changes.

Sixteen independent sources compare every lexical/mapped token field in both
PHPCS and PHPCBF modes: 32 comparisons over 518 tokens. They cover typed/untyped
and static/readonly properties, arrays, comma lists, qualified type names,
constants/modifiers, mixed methods, comments, CRLF/tabs and Unicode. Actual PHP
observations precede the initial native failure. A real quiet JSON CLI case
checks the same path through XML and LineEndings. Malformed/unsupported forms
retain explicit negative tests.

Two unchanged project probes advance: Drupal Bytes from Const to Colon, Symfony
ParameterBag from Array to Question. The sample still has one matching silence
control and seven explicit rejections. These are first adaptation blockers, not
full member/signature or ecosystem support. Source/license bytes, raw Mago counts
and all PHP reports are unchanged; only two native rejection receipts change.

Next implement signature metadata, including the observed return-type and
nullable parameter contexts. M1/M2, complete grammar/auxiliary state, annotations,
rule/PHPUnit/fixing and ecosystem gates remain open. No benchmark claim.
Exact commands and captures: compatibility/baselines/php-member-maps.json.
