# 0015: Retain raw global and per-rule pattern declarations

Status: accepted for a bounded M1 library slice. Native matching is unimplemented.

The ruleset plan now retains the pattern maps produced by processRuleset and
processRule. Rule patterns apply after properties, excludes before includes. Global
excludes apply after document rules and deferred argument batches, regardless of
XML position. Included and excluded XML documents therefore affect precedence in
the same traversal order as upstream. Mode checks apply independently at each site.

All active pattern children participate. Missing type defaults to absolute; empty,
unknown and whitespace-bearing explicit types remain unchanged. Pattern text is
not trimmed or compiled. Ordered PHP keys preserve integer/string identity;
replacing a key retains its position and updates its type and source origin.
Standard/category/file/message references use the same target expansion already
verified for rule metadata, including repeated-reference new-sniff behavior.

Patterns are separate maps within rules::Table because upstream's ignore/include
maps have insertion order independent of its diagnostic/property table. Pattern
only rules must not create diagnostic metadata targets. Ignore maps mix global
strings with per-rule arrays. A global at a rule key replaces that entire array.
The reverse operation can invoke PHP string-offset behavior; native declaration
application fails explicitly and transactionally instead. This is a recorded
unsupported collision, not an unexplained successful parity case.

The shared 100,000-operation budget counts patterns alongside overrides,
properties and array elements, including replacements and expanded targets.
Global batches and explicit rule application roll back on error. Original XML,
mode flags, missing attributes and source locations remain in plan documents.
No selected PHP is read or executed, and no dependency or upstream pin changes.

The oracle calls actual getIgnorePatterns/getIncludePatterns after processRuleset,
with PHP sniff files remaining inert. Tagged maps preserve scalar/array shape,
raw bytes, key types and order. It does not invoke registration, token listeners,
filters or diagnostic handling. All 298 expanded oracle observations passed; two
initial native tests failed and the scaffold mismatched 49/298. The implementation
matched 298/298. Twenty-five compact new layouts cover declaration semantics;
native tests additionally cover collisions, malformed batches, origins, rollback
and the shared budget. Evidence is in compatibility/baselines/ruleset-plan.json.

This does not implement regex translation, compilation or path matching. The
pinned filter, token-listener and diagnostic paths use different transformations
and matching rules, including contexts that ignore the declared type. A future
matcher must verify each actual call path, PCRE syntax/error behavior, case rules,
include/exclude precedence and platform separators before native use. Storing an
invalid regex is valid metadata behavior, not a claim that it can be executed.
Native CLI analysis remains explicitly unavailable.

Next: remaining CLI/file/stdin input handling and configuration integration.
Native pattern execution remains a file-selection/engine dependency. M1 remains
incomplete and no performance improvement or ecosystem parity is claimed.
