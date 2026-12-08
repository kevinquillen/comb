# 0011: Apply supported argument batches with protected Config state

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

settings::Settings starts from clean pinned Config defaults and applies a
reviewed argv batch to an immutable receiver, returning a new state on success.
Private protected-setting history survives calls, allowing initial CLI options
to precede XML batches. settings::apply_plan connects this to the ordered plan.
No source files, cwd, environment, persistent configuration or cache files change.

The port follows actual Config branches rather than treating all aliases as
simple last-value assignments. Ordinary long options keep their first value;
severity always overwrites both severities. Short n/w share warning protection,
verbosity/progress respect quiet mode, and trackTime remains true after verbosity
has crossed its threshold even if quiet later resets verbosity. Numeric string
prefixes use exact signed integer parsing when possible, preserving values near
PHP_INT_MAX without an intermediate floating-point rounding step. Finite floating
values clamp, while non-finite exponent conversion yields zero as observed.

Report width retains the raw auto sentinel without invoking shell/terminal
lookup; its string setter accepts digits and the regex's terminal-LF behavior,
with default 80 for other strings. Extension names preserve ordered PHP
integer/string array keys and validate PHP tokenizer labels. Cache filenames use
existing-file or existing-parent resolution with each batch's cwd. Parent checks
preserve lexical dot components before canonicalization. Ignored protected values
are not revalidated, matching upstream's early guards.

The oracle calls real Config parsing with clean static data and compares supported
settings from getSettings. Optional XML cases run actual processRuleset without
its constructor, registration or PHP fixtures. Failure comparisons cover the
first diagnostic line and process-error code, with full exception/usage text kept
in raw captures. This is not full CLI rendering or the complete Config API.

All 142 initial oracle observations passed. The scaffold mismatched 117/142 and
four initial native tests failed. The first implementation matched 142/142. The
expanded suite's missing/. cache case then exposed two mismatches, corrected with
lexical dirname handling without weakening assertions. Final coverage is 76
small cases in both modes, including complete supported CLI/XML application.

Application is transactional and bounded to 100,000 tokens and 8 MiB per batch.
A failed call returns no partial state, unlike a caught upstream exception whose
Config object may already have changed. Home/archive/process-substitution paths,
unimplemented options, persistent Config data and terminal discovery remain
unsupported. Native unit tests cover rollback, no cache writes, rejected effects
and plan integration. No full error/permission/platform parity is claimed.

Next: typed rule property/array values, overrides and exclusions, plus remaining
configuration directives. Tokenization, dispatch and native sniffs are still
required for real linting. No dependency, oracle pin or performance claim changed.
