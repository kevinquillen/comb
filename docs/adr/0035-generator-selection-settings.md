# ADR 0035: Generator selection settings

Status: Accepted

## Context

Pinned PHPCS accepts Text, HTML and Markdown generator names with ASCII case
folding and no trimming. The first accepted selection protects later values.
PHPCBF does not enter that branch and treats the option as unknown. Generator
execution/output is M5 work; M1 must preserve configuration and diagnostics.

## Decision

Model canonical names with the typed Generator enum and an optional Settings field.
Restore no generator value from arbitrary literal config keys, matching upstream.
Apply selection through shared CLI/XML/conditional file-default settings. Bare
syntax is unknown in both modes. Fix-mode values are unknown before validation,
while Check invalid names return a typed error retaining raw bytes. CLI rendering
preserves those bytes and the complete message before command-specific usage.

Retain transactional Settings applications and existing argv resource bounds.
Selecting metadata never loads a generator class or writes documentation. Selection does not bypass the native unavailable-analysis
path. Unsupported executable contexts remain outside XML admission. Existing
unsupported-option tests now use config-delete rather than the newly admitted
argument, retaining their assertions.

## Evidence

Added 24 settings layouts, 3 plan layouts and 8 terminal transactions before the
parser. Oracle baselines pass 756/404/298 observations; initial native runs fail
43/6/12 respectively. Three new native settings tests initially fail, then pass.
New settings error cases compare complete diagnostic hex, including embedded LF/NUL
and mode-specific usage. Native Unix process coverage separately preserves invalid
UTF-8 name bytes and verifies earlier errors prevent config writes without PHP.

The command harness accepts optional expected_cbf_codes to express real mode-
specific exits while retaining exact stream/status/config comparisons. The generator
upstream tests cover canonical values, first-value protection and invalid names;
additional differential cases cover PHPCBF and XML behavior. Compact records are
linked from manifest.m1_generator_selection with fixture/adapter/tool identities.

## Consequences

Generator metadata is available to future reporting work. No documentation output,
generator class or native linting support is implied. Full M1 and all-suite parity
remain incomplete; parent generator implementation features remain unstarted.
No upstream pin, dependency or executable compatibility policy changes are made.
