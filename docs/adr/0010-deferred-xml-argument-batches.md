# 0010: Select XML argv before applying CLI settings

Status: accepted for a bounded M1 library slice; native analysis stays disabled.

Ruleset argument handling has two separate phases. Before includes, processRuleset
filters directives against its depth history and emits raw argv. After includes,
it calls Config::setCommandLineValues using that document's working directory.
Config then validates/coerces values and resolves effective setting precedence.
This slice models the first phase and the deferred call order, not the latter.

The selector uses exactly Config::CLI_FLAGS_TO_SETTING_NAME: n, w and
warning-severity share warningSeverity; no-colors shares colors; no-cache shares
cache. A shallower accepted key blocks deeper occurrences. Equal-depth tokens
remain ordered duplicates. Short clusters are filtered byte by byte; missing and
empty names/values remain distinct. The selector retains XML source origins and
does not modify source bytes or apply any setting.

The ordered plan selects argv before visiting includes, then appends nonempty
batches after each document's includes. Each batch retains its physical cwd,
traversal depth and byte-preserving tokens. This order does not mean that the
last scalar value wins: the separate Config parser has its own protected-setting
and first-value behavior. In particular, severity versus warning-severity and
quiet versus progress have distinct raw selection keys despite related effects.

Planning admits deferred colors/cache toggles, report/tab width, parallel,
severity, extensions and p/s/q/v/n/w/m/l short flags. These cannot change the XML
reference graph. Unknown, executable, interactive, early-exit or traversal-changing
options fail explicitly. Standalone raw selection can describe arbitrary token
spellings but does not validate them as CLI options. Strict include APIs still
reject active arguments. No successful plan is an executable configuration.

The oracle continues running actual processRuleset, with a Config subclass
capturing its late argument calls instead of applying values. Only trusted
constructor options go through the parent Config parser. Preflight enforces the
same reviewed argument subset. Captured argv is compared in hexadecimal to avoid
lossy text decoding; cwd, depth, batch order and the existing filesystem plan
observations are also compared. This is not effective Config or CLI value parity.

All 72 initial observations passed the oracle; the old native plan mismatched
32 new argument observations. Three initial unit tests failed before the selector
was implemented. The implementation matched all 72, then the suite was extended
to 38 layouts and 76 observations with the distinct-key cases. Native tests also
check source origins, byte handling, mode filtering and unsupported options.
The old parallel-argument rejection test now checks bootstrap instead because
parallel is explicitly represented as deferred data; rejection assertions remain.

No dependency, upstream pin, configuration execution or PHP fallback changed.
Existing XML/doc bounds apply to these batches. Original compact cases and
reviewed summaries remain tracked; raw workspaces and captures remain ignored.
Next: apply and validate supported argument values with full CLI/XML precedence,
then typed properties/arrays and rule override/exclusion semantics. Tokenization,
engine dispatch and native sniffs are still required before actual linting.
