# Pinned project source probes

These eight unchanged PHP files provide early integration inputs for the single
native Generic.Files.LineEndings rule. They are not complete project corpora or
framework coding standards. No application, bootstrap, dependency installer or
project extension code executes.

```sh
cargo xtask projects fetch
cargo xtask projects verify
cargo xtask parity --suite project-probes
```

Fetch is the explicit network step. It requests only the fixed-commit resources
listed in sources.json, verifies byte lengths and SHA-256 digests, and preserves
the original source and license files under ignored .artifacts/project-sources.
The tag_object field records the object named by the tag ref; commit records its
peeled commit. Both annotated and lightweight release tags are represented.
Only provenance, hashes, raw-kind counts and report/gap summaries are tracked.
The selected source files total 47716 bytes. No full project checkout is needed.

| Project | Release | Selected files | Native result |
| --- | --- | --- | --- |
| Drupal | 12.0.0 | index.php, Component/Utility/Bytes.php | Both selected LineEndings reports match |
| WordPress | 7.0.0 | wp-content/index.php, functions.wp-scripts.php | Silence-file control matches; scripts rejects interpolation |
| Symfony | v8.2.0 | HttpFoundation/ParameterBag.php, String/Resources/functions.php | ParameterBag rejects try; string functions reject ternary |
| Laravel | v13.0.0 | Collections/helpers.php, Macroable/Traits/Macroable.php | Macroable report matches; helpers rejects match |

The full repository paths, immutable commits, tag objects and per-file digests are
in sources.json. Drupal and WordPress declare GPL-2.0-or-later; Symfony and Laravel
declare MIT. Each project's pinned license file is included in fetch/verification.
Existing incorrect resources, symlinked cache paths and missing inputs fail
explicitly. Fetch never overwrites an existing conflicting resource. Verification
and the parity suite perform no source downloads. Native process tests run without
PHP on PATH; the oracle runs separately in the pinned read-only container.

The ruleset deliberately requests CRLF while preserving the original LF source
bytes. The actual PHPCS CLI reports one fixable finding per file, confirming that
the selected rule ran. Individual native reports are compared byte for byte with
only the source cache prefix normalized. Both Drupal files, the tiny WordPress
silence-file control and Laravel Macroable match their complete LineEndings reports.
Four files return exit 16 and no JSON: the first blockers are DoubleQuote, Question,
Try and Match. Ellipsis support advances Macroable to a matching report.
Earlier unported declaration maps can still reject after raw lexical
admission completes. These
are recorded coverage gaps and are excluded from passing report comparisons.
These are individual-file comparisons under one rule; complete project and
framework-standard acceptance remains open.

A batch places completed inputs before unsupported sources and requires
exit 16 with no partial JSON. The PHP oracle also processes that complete file
list. Source and license digests are checked after both executions. Raw captures
and commands remain under ignored .artifacts/project-probes-* directories.

reference.json binds the reviewed observations to the manifest digest. Changed
reports, first rejection positions, raw-kind counts, exit statuses or stderr
require review and fail the suite. Unexpected lexer/oracle failures are not
classified as expected gaps. Raw-kind counts belong to the pinned Mago lexer;
they do not establish PHPCS token metadata parity or identify every later blocker.
No benchmark, framework parity, complete tokenizer or M1/M2 completion is claimed.
See ADR 0067 for the initial baseline, ADR 0068 for namespace/import progress,
ADR 0069 for docblocks, ADR 0070 for class/trait adaptation, ADR 0071 for arrays, ADR 0072 for members, ADR 0073 for ordinary signatures, ADR 0074 for braced conditionals ADR 0075 for expressions/static access and ADR 0076 for named construction/throw and ADR 0077 for casts and ADR 0078 for globals/loading and ADR 0079 for ordinary operators and ADR 0080 for braced foreach and ADR 0081 for empty/isset/unset and ADR 0082 for flat compound types and ADR 0083 for ordinary closures and ADR 0084 for ellipsis forms.

Project summary counts and first blockers are checked against the reviewed reference
receipts by a regression test, so advancing receipts requires matching metadata.
