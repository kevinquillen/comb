# ADR 0054: Pre-registration cached configuration diagnostics

Status: Accepted

## Context

Pinned Ruleset caches four blocking error classes before registering sniffs:
missing references, reserved Internal standard names, invalid message types and
legacy comma-separated array properties. It continues after each cached error.
Within each rule target, severity/type/message precede properties regardless of
XML child order. Includes and exclusions can contribute earlier cached messages.

ADR 0053 implemented missing-reference collection and recorded the remaining
mixed invalid-type mismatch in both modes. Returning a rule-setting error
immediately loses earlier messages and prevents later fatal XML/input errors
from taking their actual startup priority.

## Decision

Add a typed ConfigurationDiagnostic for the four reviewed classes. Retain their
order, duplicates and raw path/value bytes. Unknown lookup failures, I/O errors,
unsupported binding operations and resource limits remain fatal. Each retained
message consumes the existing cumulative work budget before storage.

Prepare rule-table changes transactionally. The public Table::apply API retains
its first-error and rollback contract. Internal startup preparation instead
continues after invalid-type and legacy-array errors, preserving valid operations
before and after them while collecting every cached message. Unsupported/resource
failures still abort without committing that rule-table change.

Pending metadata stays internal until deferred XML settings have been applied.
Public planning APIs return their established singular error shapes or typed
plural errors, without exposing a successful partial plan. Startup-finalized
errors render exact lists only with zero selected sniff paths. Planning-only and
registration-dependent cases decline exact full-process rendering.

Preserve the existing MissingReferences variant for missing-only lists and add
CachedDiagnostics for other combinations. This added public Error variant requires
downstream exhaustive matches to be updated. ConfigurationDiagnostic is exported
for typed inspection. Multiline messages receive one ERROR prefix, with caller
platform line endings inside and between messages; the final no-sniffs error is
appended once. This does not add a generic no-rules/analysis fallback.

No PHP, sniff class, autoloader, schema or analysis is executed by native code.
Upstream/oracle pins and registry dependencies remain unchanged.

## Verification

Eighteen exact full-process layouts add 36 observations across both modes. They
cover mixed/repeated errors, all four classes, mode flags, valid/inactive controls,
empty legacy values/names, Unicode-safe raw fields and fatal XML/input priority.
Initial paired execution exposed 34 mismatches; inactive controls already matched.
Eight planning layouts add sixteen observations, including nested order, multiple
property errors and expanded category targets. All sixteen initially mismatched.
Oracle-only validation passed before implementation. Exact declared message-count
checks remain in force; no error list is filtered or reduced.

Native regressions cover ordered typed inspection, public first-error rollback,
deferred file-error priority, raw multiline bytes, startup/registration guards,
fatal error conversion and shared work bounds. Portable no-PHP process tests check
the previously failing mixed case and complete multiline CLI output. A Rustdoc
example exercises the exported diagnostic type. Oracle admission remains exact
data-only failure maps; extra XML/files/contexts reject before execution.

Compact provenance and receipts are retained in
[cached-configuration-diagnostics.json](../../compatibility/baselines/cached-configuration-diagnostics.json).
The two independently recorded mixed-cache mismatches from ADR 0053 are resolved
by the corresponding paired cases in both command modes. Their older baseline
remains unchanged as historical evidence.

## Remaining work

The complete MessageCollector API and registration-time errors, warnings, notices
and deprecations remain outside this finite pre-registration scope. Unmodeled
bindings, verbosity transcripts, broader filesystem/startup failures and platform
oracle acceptance remain open. M1-03 and M1 remain partial/incomplete.
