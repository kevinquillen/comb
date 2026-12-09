# 0024: Retain selection defaults and accept them before native terminal requests

Status: accepted for a bounded M1 startup slice. Analysis remains disabled.

The shared settings model now retains standard names as bytes, ordered report
keys with null destinations, and encoding bytes. restore_selection composes the
existing modeled defaults with these values and a supplied installed-name catalog.
The earlier restore API keeps its narrower behavior. No selected XML, report class,
source content or PHP is read or executed. Unknown selections remain data until
later execution validation rather than being rejected during help/version parsing.

Standard assignments preserve duplicates and empty comma entries. Stored defaults
split without trimming; explicit options trim the whole value with PHP's byte set.
The last nonempty option wins, and empty options retain the current list. Case
normalization uses the first ASCII match from the ordered catalog. Refreshing a
catalog affects future assignments, not current values. Discovery and settings
share the catalog identity helper rather than maintaining two case policies.

Restored report_format is one key, even if it contains commas. Explicit report
lists split commas, preserve PHP integer/string key identity and order, and keep
the first report option. Report names retain case. Selecting performance in any
ASCII casing enables sticky timing, including through restored defaults. Encoding
uses ASCII lowercase and first-option protection without validation or transcoding.
Report files, named report outputs and XML selection directives still fail closed.

Native startup enumerates actual package/configured roots, restores selections,
and accepts standard/report/encoding options before help/version/config commands.
A reached standard assignment refreshes its catalog after runtime data changes;
empty values avoid unnecessary catalog lookup. Raw Unix configured path entries
are supported through a shared split-entry resolver. Non-Unix unrepresentable bytes
fail explicitly. Empty entries retain PHP's /ruleset.xml marker semantics while
remaining non-enumerable directories. No installed standard implementation or
report output is implied by selection; native analysis remains unavailable.

Twelve command transactions and twenty settings layouts bring focused observations
to 158 and 380. Oracle-only runs passed first; old native code mismatched 16/158
and 38/380. The new settings observation initially inherited a forced PSR12 option,
masking restored standard values. Correcting the probe to an explicit empty option
preserved discovery suppression while exposing actual defaults. The corrected
probe and native implementation matched all 380 observations. Historical captures
retain their original adapter hash; no upstream source or fixture was changed.

Native tests cover PHP-free prefix execution, raw encoding/standard bytes, future
catalog changes, transactional limits and raw installed paths without creating
invalid filenames. Configuration and array bounds remain explicit. No dependency,
oracle version, benchmark or speed claim changes. Next: complete startup/project/
XML composition, report destination handling and remaining M1 diagnostic gates.
M1 remains incomplete.
