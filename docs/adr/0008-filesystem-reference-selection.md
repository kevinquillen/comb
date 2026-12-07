# 0008: Select reference targets before executable rule integration

Status: accepted for a bounded M1 library slice; analysis remains unavailable.

The filesystem branches of pinned Ruleset::expandRulesetReference and
expandSniffDirectory now have an explicit selection API. It receives cwd, the
including ruleset directory, resolved installed roots and ordered history. It
returns a ruleset processing action, sniff paths or a retained Internal.* message
reference. An explicit sniff additionally reports the directory that upstream
would append to history. Nothing is loaded, registered or executed.

Lookup preserves cwd-file priority, installed standard priority, category and
sniff mapping, ignored message suffixes for selecting a parent sniff, and the
last existing matching history path when installed lookup fails. Only the
history standard basename is compared without ASCII case sensitivity. The
helper preserves PHP's lexical basename, including trailing-dot components,
which also corrects direct-root fallback in whole-standard lookup.

Directory selection traverses in filesystem order, retains lexical paths and
follows directory symlinks. Hidden descendants are filtered, while a hidden
ancestor above the selected directory is allowed. Abstract sniff files remain
in the selection because registration filters them later. The suite compares
order exactly on the same Linux fixture filesystem; it does not promise a
portable filesystem order or complete platform parity.

Three initial unit tests failed against the scaffold. All 82 initial oracle
observations passed before implementation, and the native scaffold mismatched
82/82. The first implementation mismatched only two ancestor-history paths
because host/container workspace roots were not yet normalized. Normalization
now covers that known absolute fixture workspace as well as the case root.
An expanded 92-observation suite then passed. Two trailing-dot boundary layouts
exposed four additional mismatches before the lexical basename correction.
The final suite contains 96 observations across 42 small original layouts.

The oracle uses the actual private expansion methods but intercepts recursive
processRuleset with a subclass. Fixed inert PHP-named files are never loaded,
and XML is not parsed by the intercepted method. This is filesystem selection
parity, not full ruleset expansion, autoloader, registration, overrides, engine
or CLI parity. The existing include resolver still rejects executable sniffs;
Internal.* actions must be handled explicitly by a future rule processor.

Traversal is bounded at 64 active directories and 10,000 entries. Cycles and
read errors fail the whole selection, unlike upstream's unbounded recursion
and CATCH_GET_CHILD behavior. This follows the repository's bounded-input and
fail-closed requirements, and is recorded as an explicit manifest deviation.
Home expansion and archives remain unsupported. No PHP fallback is introduced.

Next: connect selected references to an ordered ruleset plan without dropping
unsupported rule directives, then implement argument and property precedence.
Native sniff registration/execution remains a separate milestone requirement.
