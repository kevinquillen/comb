# ADR 0050: XML warning isolation across includes

Status: Accepted

## Context

Expanded-name namespace warnings can accompany fatal errors within one document.
Their lifetime across included documents needed separate verification. Pinned
Ruleset::processRuleset disables internal libxml errors after a successful parse.
A pinned PHP probe observed one buffered warning before disabling and zero after
disabling/re-enabling. Adding cross-document accumulation would need evidence.

## Decision

Keep native diagnostics local to the failing document. Full CLI observations now
confirm that successful parent, intermediate and sibling document warnings do not
appear in a later included-document failure. The failing document retains its own
reviewed warnings and fatal messages. Existing native behavior already matched;
no runtime state or parser behavior change is required.

Extend the command oracle preflight with eight exact local XML chains. The root
is selected by the fixed --standard=broken.xml command in an isolated empty
installation. Every admitted chain ends in a malformed local file before sniff
registration or analysis. Roots and the complete auxiliary path/content map must
match the reviewed literals. Extra files, altered XML, initial config, catalog
markers or additional command arguments reject before oracle execution.

This deliberately admits valid intermediate XML only as part of a guaranteed
failure chain. It does not admit arbitrary XML, external references, PHP source,
autoloaders or valid standalone analysis. Both root and auxiliary bytes are
checked unchanged after execution.

## Verification

Eight layouts run in both modes, adding 16 full-process observations. They cover
parent-only warnings, the failing child's own warning, nested documents with
clean/warning-bearing roots, siblings, repeated includes and Unicode error names
or paths. Independent receipt checks confirm the error header names the intended
child/grandchild and excludes earlier parent/child/sibling warning labels. Only
the failing-child warning case retains its one current-document alias warning.

The expanded guard's positive test failed before admission was implemented. Its
final regression rejects missing, added or altered files, appended autoload XML
and changed execution context. A portable native process regression clears PATH,
checks the complete included-file error stream/status and preserves both files.

The oracle-only and paired command suites match. No native mismatch was invented
for previously correct behavior. Compact observations, receipts and provenance:
[xml-warning-isolation.json](../../compatibility/baselines/xml-warning-isolation.json).
The prior broad parity checkpoint remains historical; this slice reruns the
affected command suite and Rust gates without relabeling other suites as new runs.

## Remaining work

Other namespace warning classes, failed bindings/declarations and unverified URI
forms remain open under M1-02. This verifies the reviewed local include matrix,
not complete XML, platform, ecosystem or M1 acceptance. Oracle/runtime pins and
dependencies are unchanged; no PHP is invoked by native configuration loading.
