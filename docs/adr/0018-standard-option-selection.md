# 0018: Select standards before XML interpretation

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

`discovery::select_standard_options` accepts already separated raw
`--standard=<value>` tokens, restored default names and an ordered installed-name
catalog. It composes pinned Config standard handling with existing project XML
discovery. It is not a full argv parser. Passing another token returns a typed
error instead of silently ignoring it.

The whole option value uses PHP's default trim byte set, then comma splitting
preserves individual entry whitespace, empty entries and duplicates. The last
nonempty option replaces the list. An empty option retains the current list but
still suppresses project discovery. Restored defaults and replacement lists use
ASCII case-insensitive matching against the catalog, retaining the first matching
canonical spelling. Unknown names and explicit paths are not validated here.

Catalog enumeration remains a separate task. The API does not guess installed
standards from paths, and the differential fixture catalog is checked against
actual pinned Standards enumeration. The existing resolved-value discovery API
remains available. XML standard arguments and complete CLI early-exit ordering
remain unsupported; no PHP or extension code executes in the native selector.

Unix option bytes are preserved, including invalid UTF-8. Other platforms reject
unrepresentable raw options. The library limits combined input entries to 100,000,
combined encoded input bytes to 8 MiB, and split lists to 100,000 names. These
explicit error boundaries differ from unbounded upstream allocation.

The expanded discovery suite retains 22 original cases and adds 18 raw-option
cases. All 40 oracle observations passed before implementation; the stub produced
17 mismatches, and the implementation matched all 40. Native tests cover catalog
order, non-ASCII folding boundaries, raw bytes, invalid tokens, filesystem errors
and resource limits. Compact baseline records retain capture and executable
hashes. This is selection parity in PHPCS mode with closed stdin, not full CLI,
XML interpretation, PHPCBF execution or diagnostic parity.

Next: native installed-name enumeration and remaining CLI/stdin integration.
Persistent configuration, complete diagnostics and native analysis remain
pending. M1 is incomplete; no benchmark or speed claim is made.
