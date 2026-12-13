# Unresolved XML model fixtures

This suite covers the XML input boundary before ruleset resolution or execution.
The 115 cases run in both PHPCS and PHPCBF modes, producing 230 comparisons.
Four inputs reference unchanged fixtures from the pinned upstream checkout;
the remaining inputs are original compact strings in `cases.json`.

The oracle uses SimpleXML and the pinned Ruleset::shouldProcessElement method
on an instance created without its constructor. It does not resolve rule paths,
load PHP autoloaders, instantiate sniffs, apply arguments, or coerce properties.
Network access is disabled. Native parsing is a pure Rust library operation.

The structural observation contains directive kind, ordered unprefixed settings,
direct text, ordered child directives, declared property form, and mode predicate
result. Schema namespace/location attributes are retained by the Rust model but
excluded from both observations. Repeated rules, properties, and array keys stay
distinct. A parsed legacy array declaration is retained input, not a claim that
PHPCS 4 accepts it during semantic resolution.

Malformed cases compare rejection only. Matching PHPCS's XML diagnostic messages,
line/column, and CLI exit status remains future integration work. Parser errors
currently expose a typed category and original byte offset. Unit tests separately
check lexical bytes, source/path-base ranges, UTF-8 truncation, unsupported syntax,
and explicit size/depth/node limits.

The adapter currently supports UTF-8 XML 1.0. DTDs, processing instructions,
alternate encodings, unknown ordinary directives/settings, unsupported namespace
bindings and unmodeled ordinary nesting fail explicitly.
No schema is fetched, no external entity is loaded, and no PHP executes. The
limits are 8 MiB of source, 128 nested elements, and 100,000 directive nodes.
These limits and unsupported features are recorded in the compatibility manifest.

Run `cargo xtask parity --suite xml-model [--oracle-only]` on Linux after pinned
oracle setup. Oracle-only mode records zero native comparisons. Fresh raw input,
oracle output, native projections, hashes, and per-case results go to ignored
`.artifacts/`. CI archives them. Only a reviewed compact summary is tracked in
`compatibility/baselines/xml-model.json`; ordinary runs never rewrite it.

A BOM-prefixed ruleset with an empty child verifies acceptance after translating
quick-xml offsets back to original source bytes. Native regressions additionally
check original root and attribute spans; the structural oracle does not compare
Rust source ranges. See [ADR 0043](../../docs/adr/0043-xml-tag-diagnostics.md).

Thirteen namespace layouts expand the suite to 46 inputs and 92 comparisons.
They verify the SimpleXML-visible unqualified settings/children/mode behavior for
declarations, defaults/resets, schema aliases, inherited/rebound prefixes, built-in
xml attributes, declaration order and reviewed warning cases. Native namespace
metadata names, values, order and source ranges have separate unit assertions;
they are not fields in the oracle projection. Schema locations remain data and
no resolver is installed. Qualified element names and unbound/reserved
prefix contexts stay explicitly unsupported. See
[ADR 0045](../../docs/adr/0045-xml-namespace-metadata.md).

Seven xsi layouts cover non-schema URI bindings, escaped URI spelling, declaration
order, child rebinding, alias equivalence and a URI warning that still parses.
Root xsi spellings remain opaque metadata and do not require the conventional
schema URI. These cases compare SimpleXML-visible settings/children/modes; raw
metadata/source ranges and compatibility views have separate native assertions.
See the follow-up in [ADR 0045](../../docs/adr/0045-xml-namespace-metadata.md).

Forty-two Unicode namespace layouts verify all reviewed range endpoints, combining
continuations, scope and declaration order, plus invalid initial characters.
Parse validity and ordinary settings/mode projection are compared in both modes.
The native metadata test separately verifies names and source ranges. Qualified
attribute names retain Unicode bytes. Qualified elements are covered below.

Fourteen qualified-element layouts verify bound roots, built-in and Unicode
prefixes, same-URI aliases, inert custom subtrees, property/array/mode controls,
direct text and malformed hidden XML. The ordinary projection excludes prefixed
subtrees exactly as SimpleXML does. Native regressions independently check their
raw QNames, ordered attributes, source ranges and semantic-child filtering.


Three missing-separator layouts verify that adjacent quoted attributes reject,
including inside inert metadata. They initially exposed six native validity
mismatches. Native parsing now enforces XML whitespace before each attribute.
See [ADR 0047](../../docs/adr/0047-xml-attribute-recovery.md).


Three additional warning-only layouts verify accepted expanded-name duplicates
in ordinary projections and mode handling. Existing native acceptance already
matched; warnings render as invalid-XML detail only with a verified fatal error.
See [ADR 0049](../../docs/adr/0049-expanded-attribute-warnings.md).


Seven retained bundled standards add fourteen structural observations, bringing
the suite to 244. Exact named imports read the unchanged reviewed XML metadata;
ambiguous source definitions and unreviewed names reject before oracle execution.
This verifies XML input structure, not complete standard expansion or sniff
execution. See [ADR 0052](../../docs/adr/0052-development-standard-catalog.md).
