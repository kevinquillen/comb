# ADR 0037: Opaque filter selection settings

Status: Accepted

## Context

Pinned Config stores the first filter= value without validation, trimming or case
folding. Empty differs from null and protects later assignments. FileList resolves
a filter class or path only later. M1 must preserve configuration without executing
built-in Git filters or custom PHP extensions. Arbitrary stored filter keys do not
restore the setting, and bare filter syntax is unknown.

## Decision

Add optional raw filter bytes to Settings, sharing CLI/XML/conditional-default
application and first-value history in both command modes. Do not constrain names
to currently bundled filters or probe path-shaped values. Keep transactionality
and existing 100,000-token/8 MiB argv bounds. Missing classes/paths can be retained
as metadata before a supported terminal action, exactly as Config permits.

Native filtering requests fail explicitly with exit 16 before constructor stdin
or XML work. This is a native unsupported-action boundary, not upstream execution
parity. No FileList resolution, filter class, Git process or PHP code is invoked.
Existing unsupported XML tests use config-show instead of the newly admitted
filter argument, retaining all rejection assertions.

## Evidence

Add 20 settings layouts, 3 plan layouts and 8 command transactions before parsing.
Oracle baselines pass 832/414/332 observations; native initially fails 36/6/10.
Two native settings regressions initially fail, then pass. Native process tests
check missing custom paths before version and unavailable filtering with malformed
XML. Unit tests cover raw invalid UTF-8/LF/NUL, empty/zero/whitespace/case, rollback,
ignored stored keys and unknown bare syntax.

Actual pinned Config and trusted XML probes export optional hexadecimal selectors
only for new filter_state cases. Terminal command probes always exit before filter
resolution. Compact baseline/final records are linked from manifest.m1_filter_selection.
Upstream FileList::getFilterClass defines the later resolution boundary; that
implementation and its downstream filter tests are not claimed as ported here.

## Consequences

Future engine work receives unchanged filter selectors. None of the filter
implementation features becomes passing from metadata support. Bootstrap/INI
contexts and the full M1 environment/XML/diagnostic/platform audit remain open.
No native linting, benchmark, dependency, pin or executable policy changes.
