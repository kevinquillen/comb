# 0014: Resolve rule exclusions before final per-document sniff filtering

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

The plan now follows processRuleset exclusions. A name with exactly four dot
components sets severity zero directly, including empty components or an unknown
sniff prefix. Other names use the same reference lookup and expansion as includes.
Missing names and inactive exclusions are ignored only as upstream specifies.
Empty names are not missing names: the lookup returns the exact missing-reference
library error instead of accidentally treating an empty native path as cwd.

Each XML document accumulates its own excluded lexical paths. Its final list
combines own and included sniffs, deduplicates lexical names, removes exact excluded
names, and then canonicalizes the survivors. A later inclusion in the same document
cannot undo its exclusion. A parent can include a sniff removed by a child because
filtering is local to each document. Lexical aliases are not collapsed early.

Expansion happens before exclusions, so the existing per-rule expanded/new-sniff
lists and included-sniff history retain their upstream meaning. Metadata is not
removed when a sniff is filtered out. Implicit message-inclusion severity changes
run first, exclusions run next, and explicit rule metadata runs last. Later explicit
message inclusion can re-enable a previously disabled message as upstream allows.

An excluded ruleset is still processed, at caller depth + 3 rather than + 2.
Its XML visits, config assignments, raw argument batches, overrides, properties
and lookup history participate normally. Its selected files contribute to the
excluding document's exclusion set. Explicit excluded sniff paths also add lookup
history. No selected PHP file is read, registered or executed.

Inclusion and exclusion expansion share one helper and the existing 100,000
cumulative path-selection budget. Existing cycle, visit, byte and directory limits
still apply; four-part severity changes use the shared metadata-operation budget.
Failures return no usable partial plan. Full CLI error aggregation/rendering and
cross-platform PHP comparisons remain pending. Home/archive reference contexts
and file-pattern matching are still unsupported.

Original XML directives and origins remain in plan documents. Only the planner's
local copy removes processed exclusions before calling rules::Table::apply. The
metadata-only table API continues to reject unresolved structural exclusions,
preventing callers from silently dropping their effects. No public API rename is
needed for this slice.

Two initial native tests failed. All 248 oracle observations passed before native
implementation; the scaffold mismatched 52/248. The implementation matched 248/248.
Twenty-six compact layouts cover file/group/message exclusions, ordering, local
scope, aliases, mode flags, missing names, XML side effects and raw library errors.
Native tests additionally cover source origins, cycles, executable-operation
rejection and standalone-table failure. Compact evidence and hashes are tracked
in compatibility/baselines/ruleset-plan.json; generated workspaces remain ignored.

Next: global and per-rule file patterns, then remaining M1 CLI/configuration work.
No dependency, upstream pin, native analysis capability or performance claim changed.
