# ADR 0069: Adapt closed docblocks before broader declaration syntax

Status: Accepted within the integration-first plan, 2026-12-19

## Decision

Translate pinned PHPCS 4.0.4 Comment.php tokenizeString/processLine/
collectWhitespace into native original-byte splits. Preserve opening/closing
markers, stars, horizontal padding, text, tags, ordered tag indexes and the
comment_opener/comment_closer fields on every piece. These fields exist before
position and scope maps and retain content/code/type insertion order. Apply the
existing visual-column/tab transformations afterwards. Docblock pieces count as
empty tokens when locating declaration names and delimiter pairs.

Admit only closed, annotation-free PHP comment tokens through the mapped adapter.
Docblock-looking inline HTML remains HTML. The old flat API keeps its admission
boundary. PHPCS directives, unfinished docblocks and the upstream unanchored tag
search case (a bare @ followed by a later tag on the same line) fail explicitly.
The latter can change reconstruction bytes and cannot be represented as borrowed
original spans. This is a lossless-input boundary, not an upstream bug fix or
complete Comment API parity. Do not silently discard instructions or manufacture
closers. Bound generated docblock pieces to 100000 across one input; excess work
returns a positioned error without partial tokens or JSON.

## Evidence and remaining work

Sixteen sources compare complete ordered lexical and mapped fields in both
PHPCS and PHPCBF tokenizer modes. They cover empty forms (including ordinary
/**/), single/multiple lines, tags, unusual stars, whitespace, CRLF/CR/LF, expanded
tabs, Unicode, invalid UTF-8 and existing function/call/namespace contexts. The
unchanged upstream SingleLineDocBlockTest.inc is retained as hex with its pinned
path/hash and BSD attribution. Its actual tokens are compared; this does not claim
full upstream PHPUnit or live-coding acceptance. Initial native comparison failed
at docblock byte 6 before implementation. A normal quiet JSON CLI case exercises
docblocks through XML and the existing LineEndings rule without PHP on native PATH.
Directive/incomplete inputs and excessive expansion have explicit failure tests.

Four unchanged project sources now advance beyond docblocks to require_once,
global or class tokens. The full sample still has one matching silence control
and seven explicit rejections: two class, two if, one trait, one global and one
require_once. These are seven coverage gaps, never passing report comparisons.
Only four rejection positions/contexts and stderr hashes change; project/license
bytes, raw-kind counts and all PHP reports remain unchanged. Mixed batches still
return exit16 with no partial JSON. No project/imported code is executed.

Next implement the observed declaration/control-flow and function-signature
dependencies, with exact metadata and unchanged project probes. M1/M2, complete
grammar/auxiliary state, annotations, rule/PHPUnit/fixing and ecosystem acceptance
remain open. No dependency/pin changes, source edits or benchmark claim.
Exact commands, comparison counts and evidence are recorded in
compatibility/baselines/php-docblocks.json.
