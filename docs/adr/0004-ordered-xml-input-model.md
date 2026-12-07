# 0004: Preserve XML configuration inputs before resolving their behavior

Status: accepted for the third M1 slice, with semantic resolution still pending.

The current configuration argument layer and discovery selector are insufficient
for XML includes, repeated rules, array properties, and future format conversion.
The new unresolved directive model retains ordered settings/children, explicit
missing versus empty values, raw lexical source, half-open byte ranges, filename,
and relative-path base. Semantic roles use typed enums. No ordered directive is
flattened into a map, and PHP coercion is deferred to the resolver. The original
XML document bytes retain comments, quotes, metadata, and whitespace.

Source order must not be confused with execution order. Pinned Ruleset processing
handles autoloads, configs, arguments, references, ini settings, files, and patterns
in separate passes with depth-dependent precedence. This slice implements only
the input adapter, property-form classification, and the exact mode predicate.
No include is followed, no standard/sniff is validated or executed, and no
configuration setting is applied. The native CLI still rejects analysis.

The XML adapter uses quick-xml 0.41.0 with default features disabled. The cached
archive checksum matches Cargo.lock; its MIT license is recorded in the dependency
ledger. Its minimum Rust version is 1.79, below the pinned 1.96 toolchain. Its only
enabled dependency is the already locked memchr package. No other registry package
version changed. The adapter uses no unsafe Rust, custom entity resolver, network
access, filesystem access, or executable extension code.

UTF-8 XML 1.0 line/attribute normalization and predefined/numeric references are
decoded while original lexical bytes remain available. Unknown directives,
settings, nesting, namespaces, alternate encodings, processing instructions, and
DTD declarations produce
explicit Unsupported errors. DTD support is unimplemented; this is not a promise
to support internal entities later. External entity loading is forbidden by the
plan. Size/depth/node limits are explicit ResourceLimit failures. No unsupported
input is silently skipped or passed to PHP. Full libxml diagnostic parity remains
pending; parser categories and byte offsets are library errors, not CLI messages.

The oracle suite observes SimpleXML inputs and invokes only the pinned private
mode predicate on an unconstructed Ruleset. Original fixtures and four pinned
upstream files are tested in both command modes. Schema metadata is retained in
the model and excluded from the structural observation. Malformed cases compare
rejection, not diagnostic text. An initial native stub mismatched all 52 original
observations, followed by a matching implementation. Six additional boundary
cases exposed six declaration mismatches across both modes; declaration checking
was tightened and all 64 expanded comparisons then matched. This is not full
XML, configuration, CLI, or M1 parity. Raw evidence remains ignored; compact
historical summaries and small fixtures are tracked.

The next slice must resolve includes and precedence, detect cycles/missing rules,
and implement typed property/array behavior before integrating XML into analysis.
TOML stays deferred to M10. A future `comb` entry point will expose `lint` and
`fix` alongside the compatibility binaries, sharing the same config/engine.
`scan` is reserved for separate future PHPStan compatibility. It does not add
PHPStan or NEON to the current PHPCS/PHPCBF milestone scope.
