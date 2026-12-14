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
fields for the explicit 17 inputs in `flat-cases.json`, in both command modes.
The 34 comparisons include integer/string code identity, PHP field order, original
byte spans, display content, tab orig_content, UTF-8/invalid-byte lengths and scalar
positions. It captures auxiliary state but does not compare it. Scope, bracket,
parenthesis, annotation and other general mapping contexts are outside this suite.
The full paired tokenizer command remains BLOCKED.

`flat-reference.json` retains 106 actual oracle tokens in compact rows for native
tests without PHP. Its header names each column and records capture provenance.
Missing original content stays null in this compact test representation; the live
comparator still distinguishes field absence and exact upstream field order.
Native tests also require explicit rejection for all 13 original seed sources
outside the current flat contract. They are not counted as passing token parity.
