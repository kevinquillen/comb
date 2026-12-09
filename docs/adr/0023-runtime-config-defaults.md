# 0023: Restore defaults once and protect runtime configuration data

Status: accepted for a bounded M1 native integration slice. Analysis is disabled.

Native startup loads supported literal configuration before parsing argv. Modeled
settings are restored using pinned Config order and coercions. Informational
presentation uses stored colors/report width; explicit CLI options retain their
normal first-value precedence. Restored values are not protected as CLI overrides.
Ordinary help/version now accepts stored literal configuration instead of rejecting
all existing files. Executable or malformed PHP still fails without execution.

Runtime wraps literal Data with per-run protection. The first runtime-set value
wins; later runtime/set/delete attempts on that key return false without changing
it. This follows setConfigData rather than inventing a persistence policy. Runtime
changes occur after restoration, so they do not retroactively change current help
presentation. Consumed runtime parameters become empty tokens in the working argv,
preserving indexes and ensuring flag-like values remain data. Earlier terminal
actions prevent later runtime effects. Original argv is not mutated.

A protected persistent operation retains the pinned success/old-value message even
when no write happens. If no config file was loaded/written, the displayed config
path stays empty. An unprotected write serializes all current data, including
runtime values. This observable behavior is deliberate and verified against actual
Config, not interpreted as a promise that temporary values can never reach disk.
Failed resource-bound updates do not add protection or change data.

Settings::restore covers fields in the existing settings model: tab width, global
and per-type severities, warning visibility, report width, progress, quiet, colors,
cache and workers. Standards, report selection and encoding remain in original
Data for other configuration layers; they are not silently claimed as restored.
Full constructor composition and XML runtime/installed-path protection are pending.
Native unsupported options and analysis continue failing closed.

The existing config command and settings suites gain 24 transactions and 14 layouts,
respectively: 134 command and 340 settings observations. Both expanded oracle suites
passed before implementation. Old native code mismatched 44/134 and 20/340; the
implementation matched both. Native tests cover stored help/CLI overrides, runtime
persistence/protection, failed protection updates and unprotected restored defaults.
No fixtures were expanded after passing. Raw evidence remains ignored and reviewed
summaries retain provenance. No dependency, upstream version or PHP execution change.

Next: complete startup composition, remaining CLI/XML behavior and exact M1 errors.
M1 is incomplete. No timing, benchmark or native analysis claim is made.
