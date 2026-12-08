# 0013: Keep diagnostic overrides and properties in one ordered rule table

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

The plan now retains explicit severity, type and message declarations and the
implicit severity changes caused by four-part message references. It follows the
pinned processRuleset and processRule branches. Internal message references select
no PHP files but retain their declarations. No diagnostic is emitted by this API.

Properties and overrides share rules::Table and its target insertion order.
Separate maps would reorder a target first introduced by an override and later
assigned properties. Target fields distinguish absent severity/type/message from
zero and empty text. Each value retains the origin that last assigned it. Original
XML remains ordered and source-aware in the plan's documents.

Only the first child of each override kind participates, with its own mode filter.
Severity, type and message are applied before properties regardless of XML order.
Severity uses the same pinned 64-bit numeric conversion as supported CLI settings;
the implementation now lives in the shared value module. Type is ASCII lowercase
without trimming and must be error or warning. Message text retains decoded bytes,
including whitespace, Unicode, placeholders and an empty string.

Four-part references can disable the sniff with severity zero and enable the
selected message with severity five. A previously disabled sniff's selected
message is re-enabled. Already included and own-directory sniff cases follow
upstream's lexical path membership and new-sniff calculation. Explicit severity
then replaces the implicit value. This is declaration planning, not diagnostic
lookup, filtering, rendering or sniff execution.

The pre-release Rust model changes Plan.properties to Plan.rule_settings and
includes::Error::Properties to includes::Error::Rules. The properties::Table,
Target and Error names remain aliases for callers of the earlier property API.
CLI behavior and XML syntax are unchanged. This API migration is recorded as a
breaking change in its feature commit.

Explicit application remains transactional. The shared table counts overrides,
implicit severities, property assignments and array elements toward a cumulative
100,000-operation budget. Unlike upstream's message collector, native planning
returns the first error and no usable partial plan. Full CLI aggregation remains
pending. Exclusions, file patterns, property schemas and class-default binding
remain unsupported and are not silently dropped.

Two initial native tests failed. All 196 oracle observations passed before the
implementation; the native scaffold mismatched 76/196. The implementation matched
196/196. The oracle observes actual metadata, including invalid-type errors and
implicit selection, without registration or execution. Native tests additionally
cover origins, transactional failure and malformed public-model children. Earlier
unsupported assertions for now-supported message references were replaced with
positive native and differential coverage; unsupported exclusion/pattern checks
remain. Compact evidence is in compatibility/baselines/ruleset-plan.json.

Next: exclusions and file patterns, then remaining M1 configuration semantics.
Engine diagnostics and native sniff execution are still required for linting.
No dependency, upstream pin or performance claim changed.
