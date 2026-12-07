# 0002: Start M1 with a scoped native CLI differential suite

Status: accepted for the first M1 implementation slice.

The bootstrap exists, but no analyzer is available. M1 begins with native
`phpcs` and `phpcbf` help/version entry points and unknown-option errors. They
preserve the observable behavior of PHPCS 4.0.4 at
`bbdc3d0532623e21838b7041a4364383a8126f96` within an explicitly limited scope.
This does not complete M1 or the remaining Phase Zero inventory work.

Argument processing follows Config.php's order: empty arguments and bare `--`
are ignored; short switches are examined byte by byte; help and version terminate
immediately; the first width/color selection wins. The argument model keeps
duplicates, lexical byte values, source positions, and ruleset origin/path-base
types. It is the argument portion of the future shared configuration model, not
a complete XML ruleset model. Include/rule/property directives and adapters must
be added before configuration parity can be claimed. TOML remains deferred.

Help definitions are exported from the verified upstream into an embedded JSON
asset. The native renderer implements wrapping, minimum width, spacing, mode
selection, and ANSI placeholders. It does not invoke PHP or replay one fixed
help transcript. The export is verified separately against the pinned source.
Third-party notices identify the translated Config/Help portions.

The first suite has 38 cases for each command. Oracle-only execution verified
all 76 cases before implementation. Fail-closed native stubs then produced 76
mismatches. After implementation all 76 comparisons matched. Five additional
width cases per command cover final LF/CRLF, repeated LF, zero, and integer
overflow. The expanded suite has 86 comparisons.

Each comparison uses an isolated fixture workspace containing a project XML
ruleset with an unavailable standard. This verifies that informational requests
exit before project ruleset resolution. The oracle sees the workspace read-only;
the native command gets the same initial bytes. Both use closed stdin, C locale,
and TERM=dumb. Captures retain raw output, status, monotonic duration, binary
hashes, and a final file snapshot. Changing output, status, or files fails the
comparison. A timeout or abnormal exit cannot pass merely by matching another
failure. The runner does not yet cover stdin, writable oracle fixtures, fixes,
arbitrary filenames, or the broader platform/PHP matrix.

Portable native regression tests use selected unmodified Linux oracle snapshots.
Only output PHP_EOL changes for the target OS; source bytes are not normalized.
Tests also run without PHP on PATH, reject executable PHP configuration, and
preserve malformed UTF-8 option bytes on Unix. Package configuration remains
unimplemented and is rejected rather than executed or silently ignored.

Auto-width uses 80 when stdin is not a terminal. Interactive probing uses stty
directly, without a shell or PHP, only when an auto-width help request reaches
that stage. Interactive and Windows PHP behavior still require differential
validation. No terminal, platform, or analysis parity claim follows from the
closed-stdin Linux suite.

The focused suite has its own Linux CI job with pinned oracle setup and captured
evidence. Rust snapshot/unit/doc tests remain in the platform matrix. The full
parity command keeps failing explicitly because all other suites remain pending.
No benchmark or native speedup claim is introduced by this CLI slice.
