# ADR 0062: Establish a real native File/rule/report path

Status: Accepted under the integration-first order, 2026-12-13

## Implementation and boundary

The new comb-engine crate binds Generic.Files.LineEndings directly from the shared
ordered Document and rule property table. It retains the original document and
uses no PHP sniff placeholders or class loading. Repeated property declarations
follow the existing table. Only direct references and the string eolChar property
are supported; includes, additional execution settings, other rules, overrides and
patterns fail explicitly.

The serial check uses the native PHPCS flat token adapter, detects the first EOL
as upstream does, records the EOL metric, applies the single-line exception and
skips further rule callbacks after the first PHP open tag. File-level mixed-EOL
warnings are preserved. JSON report bytes retain default PHP field/slash/Unicode
escaping and the platform report newline. Default check exit bits distinguish
fixable, non-fixable and combined findings. No source mutation or fixing occurs.

The development command `cargo xtask lint --standard <xml> <file>` makes this
pipeline inspectable locally without PHP or Docker. It does not replace the stable
PHPCS dispatcher or claim complete configuration, Runner, LocalFile, report or
rule parity. The stable phpcs/phpcbf entry points continue to reject analysis.
Both upstream LineEndings fixtures are retained and observed; native mapping
dependencies block their execution and are reported separately from comparisons.

## Integration findings

The actual pinned File/rule pipeline revealed that short_open_tag is 1. The raw
lexer had incorrectly hard-coded false and its documentation asserted the wrong
setting. Earlier seed cases lacked short tags, so their focused passes did not
cover it. A new regression first failed with InlineText instead of ShortOpenTag.
The lexer now enables short tags and adapts them to PHPCS T_OPEN_TAG. The live
flat and engine gates verify the oracle setting and fail on drift. The original
22-source evidence remains historical, not proof of this previously missing case.

Default enabled short tags also explain why the File oracle does not issue a
NoCodeFound warning for the empty/HTML inputs. Do not invent a warning based only
on the conditional source branch. Mixed-EOL warnings precede the rule error in
the observed JSON report, and their combination exits 3. Fixable-only findings
exit 1. These are actual File/Reporter/ExitCode observations rather than simulated
diagnostic expectations.

## Remaining work

General mapping, annotations, unsupported source syntax, standard/category native
catalog resolution, includes, full configuration binding, Runner/LocalFile inputs,
additional reports and fixing remain incomplete. Wider tabs, other encodings and
runtime settings remain unsupported. The next integration step is native catalog
resolution and stable CLI dispatch through the existing startup plan, extending
token mapping to run the retained upstream fixtures and broader real sources.
M1 and M2 are still open; no later milestone is complete and no speed claim is made.

Subsequent progress: [ADR0063](0063-php-tag-transition-mapping.md) adds closing-tag
boundaries and runs the second unchanged upstream fixture. The first fixture's
function/call/scope dependencies remain blocked.
