# Supported argument settings fixtures

Seventy-six compact cases run in both PHPCS modes for 152 observations. Each
case applies initial CLI tokens followed by explicit Config calls, or supplies
plain local XML for actual processRuleset integration. Generated files contain
inert bytes; XML admits only reviewed args and local includes. No sniff is
registered, loaded or executed, and no cache file is written.

The oracle uses the actual Config constructor and setCommandLineValues with
clean static config data. It reads getSettings directly, preserving symbolic
reportWidth=auto without terminal discovery. It exports only the supported
fields: colors/cache, cache filename, widths, parallel, severities, ordered
extension keys, verbosity, sources/progress/quiet, error recording, local mode
and timing. Extension keys retain integer/string type, order and raw string
bytes through hexadecimal encoding. Only the absolute case root is normalized.

Cases cover first-value protection across calls, initial CLI versus XML batches,
sibling and parent XML precedence, severity's unconditional overwrite, warning
aliases, quiet/progress/verbosity interactions and sticky timing. Numeric cases
include decimal/exponent prefixes, malformed suffixes, whitespace, exact 64-bit
integer boundaries, finite saturation and non-finite exponent conversion. Width
cases distinguish auto, digits, trailing LF, CRLF, signs and whitespace.

Cache cases compare current-directory resolution, existing files, missing
parents, directories, empty values, first-path protection and late batch cwd.
Trailing-dot parent checking remains lexical until the filesystem check; a
missing/.-style path must not be simplified into an existing parent. Extension
cases cover duplicates, empty/zero values, numeric versus string keys and PHP-only
tokenizer suffixes. Invalid tokens/cache paths/tokenizers compare the exact first
diagnostic line and the settings error's process exit code (16).

Full upstream exception messages, including mode-specific usage text, remain in
raw stdout captures. That usage rendering is not compared or claimed as native
CLI parity. The observer rejects executable/interactive/early-exit options,
external XML references and unsafe cache paths before actual Config calls. Files
and directory layouts remain inside disposable case roots; snapshots detect file
mutation. The native API returns no partial state on failure and never changes
process cwd or environment. Unix cache token bytes are preserved directly; other
platforms require UTF-8 cache tokens. Live PHP filesystem parity is Linux-only.

Run cargo xtask parity --suite argument-settings, optionally with --oracle-only,
after pinned oracle setup. Raw captures and generated workspaces stay ignored in
.artifacts/. The suite does not establish persistent Config-file loading,
arbitrary option support, terminal auto-width discovery or native analysis.
