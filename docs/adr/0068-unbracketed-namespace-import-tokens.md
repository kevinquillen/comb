# ADR 0068: Adapt unbracketed namespaces and ungrouped imports

Status: Accepted within the integration-first plan, 2026-12-19

## Decision

Extend the bounded mapped tokenizer with unbracketed namespace declarations,
ungrouped class/function/constant imports, aliases and qualified, fully qualified
and namespace-relative names. Reuse the existing named-function and call maps.
The older flat API keeps its admission boundary. The implementation translates
PHPCS 4.0.4 PHP.php token identity and contextual T_STRING branches, including
identifier key insertion order and import function/const retokenization. Existing
BSD attribution and upstream/PHP/Mago pins remain unchanged.

Admit these declarations only outside function scopes and parenthesis contexts.
Require their supported name/alias/comma/semicolon forms. Grouped imports,
bracketed namespaces and trait/closure use contexts need different token identities
or scope maps and continue to fail explicitly. Fully qualified special keywords
such as \true and \exit also fail until their PHPCS identities are implemented.
These guards define the admitted profile; they are not a PHP syntax validator.
No partial tokens or report escape a later unsupported input.

## Evidence and scope

Twelve sources exercise namespaced declarations, imports, aliases, multiple
imports/namespaces, all three qualified-name forms, nested function/call maps,
comments, CRLF, tabs and Unicode. Actual lexical and full PHPCS APIs establish
compact ordered references before native implementation. The first regression
failed at byte 6 on namespace. Both PHPCS and PHPCBF tokenizer modes compare all
lexical/mapped token fields; auxiliary state remains outside this focused gate.
A namespaced source also passes through the real quiet JSON CLI and existing
LineEndings rule. This does not execute the source or any imported application.

Rerunning the unchanged eight project files advances five first blockers beyond
namespace/use. The resulting blockers are docblocks in four files, if statements
in two and a trait in one. The same tiny WordPress silence file completes; seven
files still reject with exit 16 and no JSON. All source/license pins, raw-kind
counts and PHP diagnostic reports remain unchanged. Review updates only those
five native rejection positions/contexts and their stderr hashes. The mixed batch
still emits no partial native report. These are explicit gaps, not native report
comparisons, ecosystem parity or a reason to strip source headers.

Next prioritize docblock tokens, then the observed control-flow/class/trait and
function-signature dependencies. M1/M2, full tokenizer and auxiliary state, complete
rule/PHPUnit/fixing and ecosystem acceptance remain open. No timing or speedup
claim is made. Exact results and artifacts are recorded in
compatibility/baselines/php-namespace-imports.json.
