# ADR 0061: Establish PHPCS token identities and positions before general maps

Status: Accepted, 2026-12-13

## Implementation

Build on the reviewed raw byte lexer with a limited native PHPCS adapter in
`comb-tokenizer::phpcs`. Port the relevant pinned PHP tokenizer splitting,
standardisation and base Tokenizer position/tab logic. Preserve PHP integer codes
and PHPCS string codes as distinct typed values. Keep original byte ranges separate
from displayed content, character lengths and visual columns.

The current contract admits inline text, long/echo open tags, ordinary comments,
whitespace, variables, non-interpolated strings, numbers, echo, assignment and
semicolons. It joins line-comment newline bytes, splits tokens at the selected EOL,
preserves the special long-open-tag whitespace handling, and applies UTF-8 lengths
with the pinned invalid-text byte fallback. Tab replacement records original
content and uses a separate encoding fallback for each intervening segment.

The initial API accepts explicit LF, CRLF or CR and widths zero through 16. Wider
tabs and other encodings remain unsupported, rather than receiving approximated
behavior. Positions are one-based, source ranges are half-open zero-based bytes,
and lengths exclude the selected EOL. Unsupported tokens/settings and raw failures
return typed errors without partial token output.

## Verification scope

The actual unchanged pinned PHPCS tokenizer supplied the reference. The first
native reference test failed while the adapter was unimplemented. Seventeen
explicit flat inputs now compare in both command modes through
`cargo xtask parity --suite tokenizer-flat`. Compare every lexical and mapped token
field, including code type, binary content, key order, missing-versus-present
original content, positions and flat level/conditions. Retain complete ignored
captures and a compact 106-token reference for tests without PHP.

The live suite captures and validates auxiliary state but does not compare it;
that limitation is explicit in its name, scope and summary. All 13 original seed
sources outside this contract must produce explicit native unsupported errors.
They are not skipped tests or passing token comparisons. Boundary tests exercise
arbitrary single-byte suffixes and malformed settings/source.

## Remaining work

General scope, bracket, parenthesis, attribute, annotation and language-context
mapping is not implemented. Calls, blocks/declarations, docblocks, close tags,
interpolation, binary strings and other raw kinds are rejected. Supported token
streams do not establish complete PHP tokenization or native linting. The full
paired tokenizer and full project parity commands remain BLOCKED. M1 and M2 remain
incomplete, and no performance claim follows from this gate.

Next, connect the first dependency-complete native rule to a minimal serial
registry/engine and matching diagnostic output using this typed source/token
boundary. Extend token mapping as that real path requires, preserving explicit
unsupported behavior until each supported contract has oracle evidence.
