# Supported argument settings fixtures

One hundred twelve compact cases run in both PHPCS modes for 224 observations. Each
case applies initial CLI tokens followed by explicit Config calls, or supplies
plain local XML for actual processRuleset integration. Generated files contain
inert bytes; file_lists contains reviewed plain-text input lists, and XML admits
only reviewed args and local includes. No sniff is
registered, loaded or executed, and no cache file is written.

The oracle uses the actual Config constructor and setCommandLineValues with
clean static config data. It reads getSettings directly, preserving symbolic
reportWidth=auto without terminal discovery. It exports only the supported
fields: colors/cache, cache filename, widths, parallel, severities, ordered
extension keys, verbosity, sources/progress/quiet, error recording, local mode
and timing, plus ordered file targets, stdin request state and stdin path.
Extension keys retain integer/string type, order and raw string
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

Input cases cover positional files/directories, duplicates, absolute paths, names
with spaces/dashes, batch cwd, missing targets and the ignored double-dash token.
A lone dash requests stdin, preserving prior files while skipping subsequent file
validation. Lists are still opened in stdin mode, but their entries are skipped.
List lines use LF splitting and PHP default trimming (including NUL/vertical tab,
excluding form feed), and resolve relative to the batch cwd rather than list parent.
Tests cover list ordering, repeated lists, empty lines, dash-named entries and
missing lists/entries. Stdin-path tests cover canonical existing paths, missing
paths, empty/whitespace values and first-value protection. A failed raw resolution
falls back to trimmed text without retrying. XML argument cases verify input-option
depth selection, child cwd, append behavior and protected stdin paths.

Native and oracle trees are generated separately from the same templates so
@CASE@ inside list contents expands to the correct native/container root. These
are equivalent relocated inputs, not rewrites of user data. Both trees are
fingerprinted before and after execution; only case roots are normalized in output.
Oracle preflight confines every admitted path/list entry to its disposable case.
No actual stdin bytes are supplied: this suite does not test stream consumption,
implicit piped-input detection or source scanning. Native Unix tests separately
cover raw path bytes and symlinks; Windows invalid-byte paths are unsupported.
Symlink tests use valid filenames on every Unix host. When macOS rejects creation
of an invalid-byte filename, tests assert the specific filesystem error, retained
missing-input bytes and raw stdin-path fallback instead of skipping coverage.

Native calls roll back on error. The API bounds each batch to 100,000 tokens,
8 MiB combined argv/list bytes and a cumulative 100,000 target paths. It accepts
regular file lists only; non-regular/list-I/O behavior is an explicit native error,
not claimed PHP warning parity. Native tests cover rollback, resource boundaries,
protected ignored values and rejected home/archive/process-substitution contexts.

Full upstream exception messages, including mode-specific usage text, remain in
raw stdout captures. That usage rendering is not compared or claimed as native
CLI parity. The observer rejects executable/interactive/early-exit options,
external XML references and unsafe input/cache paths before actual Config calls. Files
and directory layouts remain inside disposable case roots; snapshots detect file
mutation in both generated trees. The native API returns no partial state on failure and never changes
process cwd or environment. Unix path token bytes are preserved directly; other
platforms require UTF-8 path tokens. Live PHP filesystem parity is Linux-only.

Run cargo xtask parity --suite argument-settings, optionally with --oracle-only,
after pinned oracle setup. Raw captures and generated workspaces stay ignored in
.artifacts/. The suite does not establish persistent Config-file loading,
arbitrary option support, terminal auto-width discovery or native analysis.
