# 0009: Build a non-executable ordered ruleset plan

Status: accepted for a bounded M1 library slice; native analysis stays disabled.

includes::plan connects the shared XML traversal to filesystem reference
selection. It returns original documents/config assignments, ordered rule visits
with source origins and expanded/new paths, final sniff paths and lookup history.
Strict include APIs keep rejecting sniff execution and automatic Sniffs expansion;
callers explicitly select planning when they need this additional representation.

Each visited ruleset records its physical directory in history and discovers its
own Sniffs files. Config assignments run before references using existing depth
precedence. References resolve in traversal order, so a nested ruleset's settings
and history affect later references. Own sniffs are merged before referenced
sniffs; exact lexical strings are deduplicated before final canonicalization.
Distinct raw spellings can therefore produce repeated canonical paths. This
matches the pinned processor rather than imposing a new normalization order.

Rule visits are retained in pre-order, with an including rule before its nested
rules. Their completed expansions are filled after recursion. new_sniffs uses
string difference against earlier included references in that document, before
own sniffs are merged. The original ordered XML model remains available for the
later argument/property/override layer. Properties, exclusions, executable
configuration, Internal.* operations and implicit message filtering fail explicitly
instead of returning a plan with incomplete semantics.

The oracle runs real processRuleset on a constructor-free object. There is no
registration or PHP loading, and sniff files contain fixed inert text. Preflight
admits only the reviewed XML subset and prevents external/bundled targets.
Actual debug messages provide rule-reference order/depth through an isolated
memory stream. Final files, XML visits, history, config and installed roots are
compared; per-rule expansion/new-path details and origins have native unit tests.

All 40 initial oracle observations passed; the scaffold mismatched 40/40. Two
initial native tests failed before implementation. The implementation then
matched 40/40. Boundary tests check cycles, source retention and unsupported
operations without weakening assertions. Raw captures stay ignored, with compact
provenance recorded in the manifest.

Traversal retains existing document/source and directory limits, adding a cap of
100,000 cumulative own/rule path selection occurrences before deduplication.
Cycles, resource exhaustion and lookup/read failures return no partial plan.
This is an explicit bounded-input deviation, not a full upstream error claim.
The plan neither registers native rules nor silently executes/falls back to PHP.

Next configuration work: argument precedence, typed property/array semantics,
rule overrides and exclusion behavior. Native registration and analysis remain
separate gates. The user also requested CI repair after this branch is finished;
that work follows in a separate branch.
