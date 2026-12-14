# ADR 0066: Map bounded named functions and calls before broadening lint input

Status: Accepted within the integration-first plan, 2026-12-14

## Decision

Add a mapped-token entry point alongside the existing flat adapter. Share lexical
splitting and scalar position handling, but keep flat admission unchanged. The
mapped result exposes ordered parenthesis, bracket and scope relationships,
levels and ordered conditions. Preserve integer/string code identity and field
presence, including the parent's initially null closer assignment. Follow the
pinned Tokenizer pass order rather than deriving approximate scopes from a parser.

The first mapping contract covers named functions with empty parameter lists,
curly function scopes, simple calls/method calls, nested parentheses, nested named
functions, ordinary comments and the existing flat source subset. Other scope
kinds, parameter declarations, return types, anonymous functions, annotations,
incomplete delimiters and PHP/HTML transitions inside scopes fail explicitly.
Auxiliary tokenizer state is captured but remains outside native comparison.

Match PHP insertion order when updating an existing relationship field. Opening
and closing boundary tokens retain the enclosing scope level, while interior
tokens include the function's condition. Parenthesis nesting excludes the current
pair on its own boundary tokens. Native code returns no partial stream on error.
Parenthesis and curly stacks admit 64 active entries each; nested-parenthesis and
condition snapshots share a 100,000-entry bound. Limits produce a positioned
unsupported-context error rather than uncontrolled nested-map allocation.

Connect the engine to this mapped entry point after proving token-field parity.
Do not accept function syntax with fabricated empty scopes or discard relationship
fields because the current sniff listens only for open tags. The flat API continues
to reject its original unsupported sources. No PHP executes natively and no new
registry dependency, toolchain or oracle version is introduced. Retain the pinned
PHPCS BSD-3-Clause notices for the translated mapping branches and source fixture.

## Evidence

An initial regression failed on the missing T_STRING/call context at byte 6.
Independent pinned PHP captures preceded implementation. Nine compact sources
retain all lexical/mapped fields for 207 tokens, including the unchanged first
LineEndings rule fixture at tab widths zero and four. Both command modes provide
18 live comparisons. Existing flat token comparisons remain a separate gate.
Native boundary tests reject unported grammar, incomplete delimiter pairs, excess
nesting and excessive map snapshots without returning partial results.

The serial engine now compares both unchanged upstream LineEndings source
fixtures, giving 17 report/metric/exit comparisons with no fixture rejection.
This is the scoped default File/Reporter path, not complete upstream PHPUnit
acceptance: test-class initialization, general File behavior and fixing remain
separate. Add a real quiet CLI function case to exercise startup, token maps,
dispatch and report output together. Later-input failure tests now use class
syntax because the former simple function example is intentionally supported.
The live token, CLI and rule/report captures retain their complete raw output.

Full tokenizer/auxiliary-state, M1/M2, complete rule/report/fixer and ecosystem
acceptance remain open. No benchmark or speedup claim follows from these cases.
Next, use compact pinned real-project source probes to prioritize the remaining
syntax and mapping dependencies, while retaining the existing parity gates.
