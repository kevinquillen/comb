# PHPCS tokenizer oracle fixtures

These original, compact PHP byte fixtures begin M2 under the approved integration-
first order. Run `cargo xtask parity --suite tokenizer --oracle-only`. The paired
command remains explicitly blocked until a complete native comparator exists; oracle
observations are not native parity or a working linter.

The adapter calls the unchanged PHPCS PHP tokenizer twice per input: null Config
for lexical tokens, then a Config settings container for full position, token,
parenthesis, scope, level and additional processing. Only annotations, UTF-8
encoding, tab width and EOL bytes are supplied. It bypasses Config construction,
Ruleset/sniff registration and File preprocessing; no source PHP is executed.
The execution-sentinel fixture is checked without evaluating its contents.

Every token field is retained in original order. Tagged values distinguish absent
fields from null, booleans, integers, binary strings and ordered PHP array keys.
The known IgnoreList auxiliary object's private data is reflected explicitly;
unreviewed object/value types fail. Original input and all string metadata use hex
to preserve NUL/invalid UTF-8. Code IDs retain integer versus string identity.
No messages, field names or token relationships are filtered to make Rust pass.

Derived byte ranges use orig_content when available, including tab expansion.
They refer to concatenated original token content and can be treated as input
ranges only when the separately recorded reconstruction equality is true. These
ranges are adapter-derived, not additional fields claimed to exist upstream.

The 22 cases cover empty/HTML/open tags, ordinary PHP, LF/CRLF, tabs, docblocks,
Unicode/invalid bytes, mixed tags, interpolation, heredoc/nowdoc, attributes,
types/classes, enums/match, closures, BOM, incomplete source, missing final newline,
suppression annotations, source-as-data and the pinned nesting-limit exception.
Both modes produce 44 observations: 42 token results and two expected API errors.
Unexpected crashes, stderr, missing cases, malformed metadata and incorrect
reconstruction claims fail explicitly. A PHPCS TokenizerException is recorded as
an expected outcome only for a declared case, never a silently skipped crash.

Raw captures stay ignored. A compact baseline retains digests, counts and observed
types. It does not establish the full PHP syntax/version/platform contract, native
tokenization, File/CLI preprocessing, engine behavior or framework-standard parity.

## Native flat token adaptation

`cargo xtask parity --suite tokenizer-flat` compares all lexical and mapped token
fields for the explicit 26 inputs in `flat-cases.json`, in both command modes.
The 52 comparisons include integer/string code identity, PHP field order, original
byte spans, display content, tab orig_content, UTF-8/invalid-byte lengths and scalar
positions. It captures auxiliary state but does not compare it. Scope, bracket,
parenthesis, annotation and other general mapping contexts are outside this suite.
The full paired tokenizer command remains BLOCKED.

`flat-reference.json` retains 193 actual oracle tokens in compact rows for native
tests without PHP. Its header names each column and records capture provenance.
Missing original content stays null in this compact test representation; the live
comparator still distinguishes field absence and exact upstream field order.
Native tests also require explicit rejection for all 12 original seed sources
outside the current flat contract. They are not counted as passing token parity.

## Bounded function and call maps

`cargo xtask parity --suite tokenizer-functions` compares every lexical and
mapped field for nine sources in both command modes: 18 comparisons. Compact
reference rows retain 207 tokens, with exact field order and original content
hex. They include the unchanged first upstream LineEndings fixture at tab widths
zero and four, nested function scopes, nested calls, argument lists and comments.
The source fixture path/hash is checked against the pinned checkout.

The `comb_tokenizer::phpcs::mapped::tokenize` API returns scalar tokens plus
ordered relationships, level and enclosing conditions. It shares byte splitting
with the flat adapter. This original function profile covers empty parameter lists;
later declaration, type and closure profiles extend the shared adapter. Annotations,
incomplete delimiters and PHP/HTML transitions inside scopes remain unsupported. Depth and cumulative map-entry bounds return explicit
errors without partial tokens. Auxiliary state is retained by the oracle but is
not compared natively. This does not complete M2 or the full tokenizer gate.


## Unbracketed namespaces and ungrouped imports

`cargo xtask parity --suite tokenizer-namespaces` compares all ordered lexical
and mapped fields for twelve sources in both tokenizer modes: 24 comparisons.
The compact references preserve original bytes, spans, PHP integer/custom codes,
positions, relationships and condition order. Namespaced function/call scopes,
class/function/constant imports, aliases, comma lists, qualified/fully qualified/
namespace-relative names, comments, Unicode and expanded tabs are included.

Grouped imports, bracketed namespaces, trait/closure uses and fully qualified
special keywords remain explicit errors. The flat API keeps its original scope.
This gate does not compare auxiliary tokenizer state or complete PHP grammar.
See [ADR 0068](../../docs/adr/0068-unbracketed-namespace-import-tokens.md).


## Closed docblocks

`cargo xtask parity --suite tokenizer-docblocks` compares every lexical/mapped
field for sixteen sources in both tokenizer modes: 32 comparisons. Compact
references retain 362 tokens, including the unchanged upstream single-line
comment fixture. Each docblock piece preserves content/code/type field order,
comment opener/closer indexes, and tag-list presence/order before positions/maps.
Source bytes, expanded tabs, CRLF/CR/LF, tags and existing scope contexts are checked.

Annotations, unfinished docblocks and non-lossless upstream bare-@ tag-search
cases remain explicit errors. Expansion is capped at 100000 docblock pieces per
input. Inline HTML is not promoted to a PHP comment; the flat API is unchanged.
This is scoped field comparison, not full Comment/PHPUnit or auxiliary-state parity.
See [ADR 0069](../../docs/adr/0069-closed-docblock-tokenization.md).


## PHPCS class and trait adaptation

Mago supplies raw PHP tokens. `cargo xtask parity --suite tokenizer-classes`
checks their PHPCS adaptation: all ordered lexical/mapped fields for sixteen
sources in both command modes, 32 comparisons and 417 reference tokens. Named
class/trait headers, inheritance, simple methods and nested scope conditions are
covered, alongside modifiers, comments, namespace-relative bases and tab positions.

Later member/signature/type profiles add bounded properties/constants and ordinary
methods. Trait composition, anonymous classes, interfaces/enums, contextual keyword
names and unported declaration forms remain explicit errors.
The flat API is unchanged. Existing mapping limits and no-partial-output behavior
apply to class scopes too. No auxiliary-state, complete PHP/PHPUnit or ecosystem
parity is implied. See [ADR 0070](../../docs/adr/0070-named-class-trait-token-maps.md).


## PHPCS array adaptation

`cargo xtask parity --suite tokenizer-arrays` compares complete ordered lexical
and mapped fields for twenty sources in both command modes: 40 comparisons and
410 reference tokens. Mago remains the raw lexer. Long-array parenthesis owners,
square links and PHPCS's reverse short-array classification are checked with
nested arrays, access/dereferencing, keys, literals, comments and existing scopes.
Mapped tokens retain optional original lexical names/codes for stage differences.

Later cast/operator profiles extend admitted expressions and references.
Later ellipsis profiles add expression unpacking. Destructuring, DNF types and
unported keyword contexts remain
explicit errors. Separate member/signature profiles cover bounded declarations. Square nesting is bounded to 64 entries; mixed/missing delimiters fail
without partial output. The flat API is unchanged. No auxiliary-state or complete
PHP/PHPUnit parity is implied. See [ADR 0071](../../docs/adr/0071-array-expression-token-maps.md).


## PHPCS member declarations

`cargo xtask parity --suite tokenizer-members` compares complete lexical/mapped
fields for sixteen sources in both command modes: 32 comparisons, 518 reference
tokens. Simple properties, modifiers, single types, untyped constants and literal/
array defaults reuse existing class/trait maps over unchanged Mago lexing.

Hooks/promotion, nullable/compound types, typed/global constants, trait composition
and general signatures remain explicit errors. Defaults never execute; calls and
variables are outside the admitted default profile. The flat API and existing
bounds remain unchanged. See [ADR 0072](../../docs/adr/0072-bounded-member-declarations.md).


## PHPCS ordinary signatures

`cargo xtask parity --suite tokenizer-signatures` compares all lexical/mapped
fields for eighteen sources in both modes: 36 comparisons and 520 reference tokens.
Ordinary parameters, simple/nullable types, admitted defaults and return types/
statements reuse existing maps. Nullable properties share the type profile.
The distinct nullable-marker field orders in parameters/properties versus returns
are preserved. Mago remains the raw lexer.

Later type profiles admit flat compound/contextual/literal/callable types.
Later closure profiles admit ordinary anonymous/static functions. DNF types,
references, promotion, capture/arrow forms and semicolon methods remain
explicit gaps. Stray colon/question syntax
is rejected; no general ternary/label support is implied. Historical profiles above
retain their original fixture scopes; newer member/signature support is additive.
See [ADR 0073](../../docs/adr/0073-ordinary-function-signatures.md).


## PHPCS braced conditionals

`cargo xtask parity --suite tokenizer-conditionals` compares all lexical/mapped
fields for sixteen inputs in both command modes: 32 comparisons, 508 tokens.
Braced if/elseif/else owner/scope/condition maps are checked over unchanged Mago
lexing with admitted negation, boolean/comparison tokens, nested declarations,
comments and existing class/signature/array contexts.

Unbraced/alternate syntax, separate else-if spelling, orphan branches and other
control structures remain explicit gaps. This is not general PHP/PHPUnit or
auxiliary-state acceptance. See [ADR 0074](../../docs/adr/0074-braced-conditional-maps.md).


## PHPCS expressions and static access

`cargo xtask parity --suite tokenizer-expressions` compares all lexical/mapped
fields for eighteen sources in both modes: 36 comparisons, 401 reference tokens.
Arithmetic/signs/power, coalescing and bounded static methods/properties/constants/
class-name access preserve exact PHPCS identities over unchanged Mago lexing.

Dynamic braces, parenthesized class expressions, contextual keyword members,
assignment/bitwise operators and broader default expressions remain explicit gaps.
`::class` is admitted as a string token. Static access never invokes source code.
See [ADR 0075](../../docs/adr/0075-expression-static-access.md).

Named construction and throw cases bind actual pinned lexical/mapped fields in
construction-cases.json and construction-reference.json. Fifteen sources (328
tokens) cover named/qualified/relative/self/parent/static classes, constructors
with or without parentheses, nested arguments/arrays, throw/coalescing, braced
conditions, dereferencing, comments and CRLF/tabs. Native tests compare all fields;
`parity --suite tokenizer-construction` compares both PHPCS and PHPCBF modes.
Anonymous/dynamic construction and declaration defaults remain explicit gaps.
No constructor or source code executes. This is bounded token adaptation over
Mago, not complete grammar or auxiliary-state parity. See ADR 0076.

Cast cases bind actual PHP8.5.12 lexical/mapped fields in cast-cases.json and
cast-reference.json. Twenty-one sources (289 tokens) cover every current/legacy
cast spelling, aliases/case/spacing, tabs/CRLF, chained casts, arrays, named
functions and conditionals, plus ordinary non-cast parentheses. Both PHPCS and
PHPCBF modes are compared by `parity --suite tokenizer-casts`. Tabs inside casts
remain original bytes and count as one column; only PHPCS-approved token kinds
receive tab expansion. Native guards reject newline/interletter cast grouping,
binary-prefixed strings and cast defaults. Vertical tabs/form feeds fail as
unsupported PHP bad characters. Actual PHP boundary observations remain in the
ignored cast-boundaries artifacts and are hashed in the baseline. No cast or
source executes; legacy token support does not imply PHP evaluation validity.
See ADR 0077.

Loading cases bind actual PHPCS lexical/mapped fields in loading-cases.json and
loading-reference.json:19 sources/349 tokens,38 comparisons across both PHPCS and
PHPCBF modes via `parity --suite tokenizer-loading`. They cover ordinary global
lists/trivia, include/require forms, parenthesized/nested path operands, magic
constants/case, concatenation, named scopes/conditions and CRLF/tabs. No included
file is read or magic constant resolved. Dynamic globals, empty operands, broader
defaults/contextual names and __PROPERTY__ remain explicit gaps. See ADR 0078.

Operator cases bind actual lexical/mapped fields in operator-cases.json and
operator-reference.json:23 sources/439 tokens,46 comparisons across PHPCS/PHPCBF
via `parity --suite tokenizer-operators`. They cover ordinary operator families,
instanceof, reference assignments/long-short arrays, named scopes/conditions,
comments/case and CRLF/tabs. Ampersand retains code/type/content field order.
Malformed logical-assignment text preserves separate PHP tokens; syntax validation
is not implied. Compound/reference declarations, destructuring/unpacking, pipe
expressions, operator defaults and contextual names remain explicit gaps. See ADR0079.

Iteration cases bind actual lexical/mapped fields in iteration-cases.json and
iteration-reference.json:19 sources/566 tokens,38 comparisons across PHPCS/PHPCBF
via `parity --suite tokenizer-iteration`. Braced foreach retains parenthesis owners,
scopes, conditions and levels for ordinary variable/key/reference-value targets.
Nested loops/conditions, array/call sources, break/continue, comments/docblocks and
CRLF/tabs are covered. Unbraced/alternate forms, destructuring/dynamic targets,
reference keys, other loop kinds and malformed headers remain explicit gaps.
Depth64 passes and depth65 rejects atomically. No iteration/binding executes.
See ADR0080.

Construct cases bind actual lexical/mapped fields in construct-cases.json and
construct-reference.json:20 sources/439 tokens,40 comparisons across PHPCS/PHPCBF
via `parity --suite tokenizer-constructs`. Empty/isset/unset retain parenthesis
owners/nesting and existing surrounding conditions without creating scopes. Cases
cover nested/multiple arguments, array/property access, expressions, named scopes,
braced conditions/iteration, trivia/case/CRLF/tabs, qualified-name controls and
legacy (unset) casts. No operand or binding is evaluated/removed. Missing/empty
arguments, unsupported names/defaults and other constructs fail explicitly; depth64
passes and depth65 rejects atomically. See ADR0081.

Type cases bind actual lexical/mapped fields in type-cases.json and
type-reference.json:26 sources/644 tokens,52 comparisons across PHPCS/PHPCBF via
`parity --suite tokenizer-types`. Flat unions/intersections, tested literal/
contextual/callable atoms, properties/parameters/returns, nullable controls, defaults,
qualified names and trivia/CRLF/tabs preserve lexical operator identities and
mapped type identities/order. Expression operators retain their original identities.
DNF, mixed/nullable compounds, reference declarations, typed constants and
broader defaults remain explicit gaps. Type names never resolve. See ADR0082.

Closure cases bind actual lexical/mapped fields in closure-cases.json and
closure-reference.json:24 sources/708 tokens,48 comparisons across PHPCS/PHPCBF via
`parity --suite tokenizer-closures`. Ordinary anonymous/static closures retain
lexical T_FUNCTION310 and mapped T_CLOSURE, including containing-condition values
and field order. Named/nested/function-call/array controls, admitted signatures,
class bodies, conditions/iteration, namespace/imports and trivia/CRLF/tabs are covered.
Captures, reference signatures, arrows, anonymous classes and broader
defaults stay explicit gaps. No closure/source executes. See ADR0083.

Ellipsis cases bind actual lexical/mapped fields in ellipsis-cases.json and
ellipsis-reference.json:26 sources/525 tokens,52 comparisons across PHPCS/PHPCBF
via `parity --suite tokenizer-ellipsis`. Final variadic parameters, call/array
unpacking and first-class callable forms retain T_ELLIPSIS404 fields. Cases cover
admitted type families, methods/closures, trailing commas, argument/array nesting,
comments/CRLF/tabs and a numeric-dot control. References/captures, DNF, non-final/
defaulted variadics, unsupported positions and broader defaults fail explicitly.
Nothing is expanded, invoked or created at runtime. See ADR0084.
