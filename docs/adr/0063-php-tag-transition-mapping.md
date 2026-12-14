# ADR 0063: Preserve PHP/HTML transition bytes and run the second rule fixture

Status: Accepted, 2026-12-14

## Observed contract

Actual pinned tokenizer output for the unchanged LineEndingsUnitTest.2.inc shows
that a closing tag owns its following newline, including CRLF. The raw lexer
returns those bytes as inline text. Adaptation must extend the closing-tag span
and remove exactly those bytes from subsequent inline text, preserving remaining
HTML/newline tokens, positions and field order. EOF and adjacent PHP tags require
no invented empty token.

PHP's line-comment adjustment joins LF-CR but leaves a standalone CR as whitespace.
The prior adapter incorrectly joined the latter and did not join the full former
sequence. Correct these boundaries using raw spans and configured-EOL splitting.

## Implementation and evidence

Recognize T_CLOSE_TAG with pinned integer code 396. Preserve original ranges,
display positions and PHP key order through the existing typed flat adapter.
Compare every lexical and mapped token field for 26 inputs in both modes,
including mixed tags, closing-tag EOF/LF/CR/CRLF boundaries and line comments.
The new reference test failed at the unsupported closing tag before implementation.

The unchanged second upstream LineEndings fixture now passes the complete flat
token-field comparison and native File/rule/JSON/default-exit/metric comparison.
Its source path and digest remain verified against the pin. It moves from an
explicit rejection to a stronger positive comparison; fixture bytes and expected
PHP output are unchanged. The original mixed-tags seed likewise moves from
rejection to exact token comparison.

One upstream fixture still requires function, call and scope mapping. It remains
explicitly blocked and is not a native comparison. The development contract uses
declared default settings and is not the complete upstream PHPUnit harness,
Runner/CLI contract or full rule gate. M1/M2 and later milestones remain open.
No fixing, corpus or speed claim follows. Native catalog/startup integration and
broader token maps remain next.
