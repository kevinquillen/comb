# 0022: Expose persistent configuration commands through native binaries

Status: accepted for a bounded M1 native command slice. Analysis remains disabled.

Native entry points now dispatch config-set, config-delete and config-show when
reached through the supported informational prefix. Arguments immediately following
mutation commands are raw data, including flag-like strings. Commands exit without
processing suffix arguments. Earlier help/version/unknown actions prevent mutation.
Unsupported prefix operations remain explicit errors, not silently ignored flags.

The configuration path is CodeSniffer.conf two directories above the executable,
matching the existing package/bin convention. With Cargo's development layout this
is target/CodeSniffer.conf. Existing regular files are read with a bounded literal
parser. Missing/non-file paths supply empty data as upstream specifies. Setting
writes exact verified Config bytes; deletion of an absent key creates no file.
Display sorts keys using PHP-style regular numeric/string comparison, aligns names
by byte length and preserves raw key/value bytes. Success/error output uses target
PHP_EOL, while persisted files retain the upstream LF writer format.

The safe parser completes before mutation, and encoding completes before opening
for write. Executable PHP and oversize input therefore cannot clobber an existing
file. Errors fail closed. Writes follow filesystem and symlink semantics rather
than introducing an atomic-replacement or concurrency guarantee. Input/data/output
are bounded to 8 MiB; codec entry limits remain. I/O failure rendering and arbitrary
numeric sorting edges beyond the scoped fixtures are not claimed as complete parity.

Restored defaults and runtime-set protection remain pending. Existing persistent
configuration still causes ordinary help/analysis entry paths to fail explicitly;
config commands can read and manage it without pretending all settings are applied.
No PHP or extension code executes natively. No new dependency is introduced.

The dedicated suite uses actual native processes and unchanged Config copies in
disposable installations. The original checkout/tools are mounted read-only; only
oracle fixtures are writable. Each command's output/status and resulting file
bytes are compared. Known package paths are represented by one explicit identity.
Twenty-six layouts yield 86 PHPCS/PHPCBF observations. All oracle cases passed
first; old native binaries mismatched 78/86; implementation matched all 86. Native
process tests separately cover failure/non-execution boundaries and no PHP on PATH.
Raw evidence stays ignored; compact fixtures/summaries are tracked and CI runs the
suite. There is no benchmark or diagnostic/native-analysis parity claim.

Next: runtime overrides and restored defaults, followed by remaining CLI/config
composition and M1 diagnostic gates. M1 remains incomplete.
