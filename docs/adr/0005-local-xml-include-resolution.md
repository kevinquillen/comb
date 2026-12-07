# 0005: Resolve local includes before installed-standard and sniff expansion

Status: accepted for a bounded M1 library slice; full resolution remains pending.

The resolver reads immutable source documents without changing process cwd.
Dot-prefixed references use the canonical including file's parent. Absolute local
paths are accepted, and directory references select ruleset.xml. Canonical paths
identify active-stack cycles, while repeated off-stack includes remain distinct
visits. Every parsed document and effective raw assignment retains provenance.

Each document collects active config directives before following rule references,
matching upstream's separate passes. Shallower assignments win. At equal depth,
the last assignment replaces the value without moving its insertion slot.
Includes increase upstream depth by two. Values are collected, not applied to
PHP runtime config; installed_paths and other setting side effects are pending.

Named standards/sniffs, bare cwd-relative references, home expansion, Sniff.php,
automatic Sniffs directory expansion, active rule overrides, and other active
operations fail explicitly. Inactive modeled directives follow upstream's mode
predicate. Missing-ref rules are retained in the document but skipped as upstream
does. No resolver path invokes PHP or extension code. No partial result escapes
after an error. Limits are 64 active documents, 256 visits, and 16 MiB cumulative
input, read with bounded buffers; the XML adapter's per-file limits also apply.

The focused oracle observes actual processRuleset visitation and a controlled
temporary setting. It preflights all reviewed fixture XML before processing,
including inactive branches, preventing executable directives or external reads.
The native stub recorded 16 mismatches before implementation; the implemented
scope matches all 16 observations. Unit-only cycle/missing/error and symlink
checks are separate from CLI/error-message parity. Full upstream fixtures and
oracle versions were not changed, and no new dependency was added.

Next work must add installed-standard/sniff lookup, include-depth argument
precedence, rule overrides, and typed property/array semantics. CLI analysis
remains unavailable. This slice does not complete M1 or establish ecosystem parity.
