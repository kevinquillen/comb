# 0021: Read persistent configuration as literal data

Status: accepted for an M1 data codec slice. Native analysis remains disabled.

Upstream includes CodeSniffer.conf as PHP. Native execution cannot invoke PHP or
run arbitrary configuration code. The persistent data module therefore accepts
one literal phpCodeSnifferConfig array assignment and rejects unsupported syntax
with a zero-based byte offset. It supports the long form emitted by Config and
the short string-valued array form in CodeSniffer.conf.dist. It is not a PHP
interpreter. Executable expressions, interpolation, comments, scalar/nested values,
implicit keys and additional statements fail explicitly.

Keys and values retain bytes. Canonical signed 64-bit decimal keys preserve PHP
array-key identity; other spellings remain string keys. Updating retains position;
deleting removes the entry; reinsertion appends. A private index avoids scanning
all prior keys while parsing. Data mutation has no autoloader or runtime-set
protection effects. These belong to later Config integration.

Serialization matches the pinned Config writer bytes, including its wrapper,
insertion order, integer key spelling, quote/backslash escaping, raw newlines and
NUL concatenation. The parser admits only single-quoted strings and exact literal
NUL tokens, optionally concatenated. Source/data/encoded output are bounded to
8 MiB, and key/parsed-entry counts to 100,000. Limit failures preserve data rather
than returning a partial state. There are no filesystem operations in this API.

Twenty-two compact hex-data cases compare actual Config temporary setters and
var_export output with native parsing, updates, serialization and round trips.
All oracle cases passed first, the stub mismatched 22/22, then implementation
matched all 22. Native tests cover executable rejection, malformed and truncated
input, offsets, bytes, mutation limits and output expansion. A dedicated parity
command runs in CI; raw evidence stays ignored and summaries stay compact.

Next: persistent file location/loading/writing, runtime protection, restoration of
defaults and config CLI commands/diagnostics. Existing native entry points still
reject persistent configuration, so no unsupported configuration is skipped.
No dependency, oracle version or upstream source/fixture changes. M1 remains
incomplete, and no benchmark or speed claim is made.
