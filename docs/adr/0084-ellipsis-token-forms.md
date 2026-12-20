# ADR 0084: Adapt variadics, unpacking and callable ellipses

Status: Accepted within the integration-first plan, 2026-12-20

Keep pinned Mago as raw lexer. Adapt T_ELLIPSIS404 for final variadic parameters,
call/array unpacking and first-class callable syntax. Ordinary function/closure
signatures admit one terminal variadic parameter with an optional admitted type,
no default and an optional trailing comma. Declaration markers distinguish those
ellipses from expression positions. Arrays retokenize before expression admission,
so unpacking begins at an array literal, not an array-access opener. Expression
ellipses require an admitted argument/element prefix and operand or sole callable
ellipsis. No argument expansion, array construction or callable creation executes.

References, captures, DNF types, non-final/defaulted/missing variadic parameters,
unsupported ellipsis positions, named arguments and broader initializers remain
explicit gaps. Earlier negative cases for newly admitted forms move into actual
positive differential coverage; reference/empty-unpack boundaries remain tested.
Existing flat/resource/atomic-output guarantees remain. A numeric-dot control
preserves PHP's number/concatenation tokens rather than treating text as ellipsis;
this remains token adaptation, not full PHP syntax/semantic validation.

Twenty-six sources (525 reference tokens) cover untyped/ordinary/nullable/callable/
union/intersection variadics, methods/closures, trailing commas, mixed parameters,
call/method/constructor/variable invocation, long/short/nested array unpacking,
first-class function/method/variable forms and comments/CRLF/tabs. Read pinned PHP
T_ELLIPSIS handling and type navigation. Actual PHP captures precede implementation;
the initial native test rejects ellipsis at byte17. Both PHPCS and PHPCBF modes
compare every lexical/mapped field:52 comparisons. A real quiet JSON CLI case
covers XML/rule/report integration. No reference/capture behavior is inferred.

The unchanged Laravel13 Macroable trait now matches its complete LineEndings JSON
report, exit1 and empty stderr. Only its native rejected-to-compared status,
exit16-to1 and stderr digest change. Original source/license bytes, raw kinds,
PHP report hash/totals and all other receipts are unchanged. Four files now match
(both Drupal inputs, WordPress control, Macroable), with four explicit gaps:
DoubleQuote, Question, Try and Match. Project summary counts/blockers stay bound
to reviewed receipts; mixed batches still reject with exit16 and no partial JSON.
These are one-rule/individual-file reports, not complete tokenizer-field or
framework/project acceptance.

Local gates pass:364 unit/integration tests,24 doctests, formatting, Clippy,
Rustdoc, workspace build, all focused live suites and inventory/coverage/status.
Evidence: compatibility/baselines/php-ellipsis-maps.json. Full parity stays BLOCKED;
M1/M2, complete grammar/auxiliary/annotations/rules/PHPUnit/fixing/ecosystem gates
remain open. No dependency/pin change, source mutation or benchmark claim. Next
extend live project validation to compare complete exported lexical/mapped token
fields for completed inputs, then address ternaries/interpolation/try/match gaps.
