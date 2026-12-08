# 0012: Preserve typed rule property declarations before sniff binding

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

The ordered filesystem plan now carries a property table. It follows the pinned
Ruleset::processRule target expansion and declaration ordering, then exposes the
value conversion from getRealPropertyValue. Documents retain original XML bytes,
attribute values, order and origins. This typed view does not replace source XML
or instantiate PHP sniff classes.

Each target and property name uses PHP integer/string key identity with insertion
order. Canonical signed 64-bit decimal keys become integers. Scalar conversion
trims PHP's default byte set and recognizes empty, true, false and null values;
numeric strings stay strings. Arrays retain explicit keys, duplicate-key positions
and the pinned PHP 8.5 negative append index behavior. Appending past INT_MAX
fails without integer wrapping.

Only the first properties group participates, with independent mode checks on
groups, properties and elements. A rule applies after its nested references.
Standard/category expansion applies declarations to newly selected sniff codes;
repeating a reference does not rewrite previously expanded codes. Scope and array
extension policy are retained for future schema-aware binding. Extending a prior
array inherits its earlier extension flag. Replacing an array resets that flag.
The target expansion deliberately preserves duplicate codes, including references
with a component of zero, because upstream array_filter treats it as false.

A failed application leaves the table unchanged. Cumulative property assignments
and element operations are limited to 100,000, including replacements. Legacy
comma-array syntax produces the pinned library error. Scalar-to-array extension,
inline name[] binding and other unsupported operations fail explicitly. No full
CLI error aggregation, sniff property schemas or class-default merging is claimed.
The bounded library operation is transactional even when upstream would retain
partially applied metadata or emit warnings.

The existing ruleset-plan oracle now admits reviewed property declarations while
keeping all fixture PHP files inert. It runs actual processRuleset/processRule and
reflects actual getRealPropertyValue without registration. Explicit JSON tags
retain integer/string key identity, byte values and insertion order. One reviewed
legacy error must be singular and exact; unexpected errors remain blockers.

Two initial native tests failed. All 120 expanded oracle observations passed;
the native scaffold mismatched 44/120. The implementation matched 120/120,
including the original planning and deferred-argument cases. Additional native
tests cover byte trimming, overflow rollback, unsupported binding and resource
limits. Summaries and hashes are retained in compatibility/baselines/ruleset-plan.json;
raw workspaces remain ignored. No dependency, upstream pin or performance claim
changed.

Next: rule overrides and exclusions, followed by remaining M1 configuration
semantics. Property schema validation and class-default binding depend on the
native registry. Tokenization, dispatch and native sniffs still precede linting.
