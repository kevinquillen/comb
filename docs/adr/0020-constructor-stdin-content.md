# 0020: Capture constructor stdin before XML defaults

Status: accepted for a Unix nonterminal M1 library slice. Native analysis is disabled.

`Settings::read_nonterminal_stdin` captures a caller-selected owned Unix reader
using safe descriptor polling and buffered line reads. Poll waits last up to
200 ms, matching Config's readiness interval. Already buffered bytes remain ready.
EOF or a readiness timeout ends capture. This is not a deadline for a started line:
a writer can keep that read blocked until newline or EOF, as upstream fgets can.
No global descriptor, terminal state, PHP process or source analysis is touched.

The caller invokes capture after successful initial CLI parsing, before later
XML/batches. `apply_plan_from` resumes the existing deferred plan on initialized
settings without resetting private protection or probing stdin again. Earlier
files remain. Captured meaningful input sets stdin and content protection, so
later paths are skipped, including XML file defaults. Ordinary XML flags still
apply. Empty or PHP-whitespace-only bytes retain the prior request/content state,
including an explicit dash with no content. Meaningful payloads keep all original
bytes, including whitespace, CRLF, NUL and invalid UTF-8.

The reader is closed on return. Capture errors preserve the receiver and return
no partial settings. Captured bytes are bounded to 8 MiB, an explicit deviation
from unbounded upstream accumulation. The capture method is Unix-only. Frontend
terminal detection, explicit terminal reads, Windows constructor bypass and
Runner's later blocking stdin read remain unimplemented integration boundaries.
Callers must not pass a stream whose terminal/readiness semantics they have not
selected. Character-device and signal-interruption parity are not claimed.

Readiness uses rustix 1.1.4 with its event feature. That version, archive checksum
and permissive license were already in the reviewed locked dependency inventory.
The safe poll API and implementation were reviewed before promoting the existing
crate to a direct Unix dependency. No package/version was added and no unsafe
code was introduced in this repository. Windows builds need no event dependency.

Twenty compact stdin cases expand argument-settings from 272 to 312 observations.
The adapter starts a trusted copy of itself for each input case, with a finite
regular file on stdin, so the real Config constructor observes content before
XML processing. PHP and Rust see equivalent read-only input bytes. Child stdout,
status/stderr checks and adapter hashes retain provenance. Input is never PHP
extension code. Separate Unix socket tests verify timeout, EOF and buffered lines.
Three native tests failed against the stub; all 312 oracle cases passed first,
the stub mismatched 24, then implementation matched all 312. Timed PHP writers and
live platform PHP comparisons remain pending. There is no speed claim.

Next: remaining native CLI/configuration composition, persistent settings and
complete diagnostics. Tokenization and native analysis remain pending. M1 is
incomplete; the native binaries still reject analysis and unsupported stdin use.
