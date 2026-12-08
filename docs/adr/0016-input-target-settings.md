# 0016: Select input targets without reading source or stdin content

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

Supported Settings now carries files, stdin and stdin_path alongside its existing
options. It follows Config::setCommandLineValues, processFilePath and the file-list
and stdin-path branches. Positional targets append canonical existing files or
directories, preserving duplicates. Double-dash is ignored, not an end-of-options
marker. A lone dash sets stdin without removing prior files; subsequent paths are
ignored before validation. Stdin content and implicit pipe detection are separate.

File lists are resolved and opened even in stdin mode. LF-separated entries use
PHP default trimming and skip empty lines, then use the same target append path.
Relative entries resolve from the current batch cwd, not the list's parent. List
entries named dash or double-dash are literal paths rather than CLI switches.
No selected source file is read, parsed, executed or modified. List contents alone
are read as data.

Stdin-path protects its first value across calls. Existing raw paths canonicalize;
failed resolution retains trimmed text without trying resolution again. Thus an
empty value can resolve cwd, while whitespace can fall back to empty text. The
settings API records this path without enabling stdin or opening the stream.

Input options also flow through reviewed XML argument selection and the existing
apply_plan path. Depth protection, batch cwd and Config's first-value rules remain
separate stages. XML file directives and their conditional default-file behavior
remain unsupported; native frontend integration is not completed by this slice.

Calls remain transactional. Each batch admits at most 100,000 tokens and 8 MiB
combined token/list bytes; states admit 100,000 target paths. Home/archive/process
substitution and NUL-bearing path probes fail explicitly. Lists must be regular
files; list I/O failures are typed rather than PHP warnings or partial mutation.
The Unix path adapter retains raw bytes; other platforms require valid UTF-8 tokens.
Settings::Error adds MissingInput, MissingFileList and FileListRead variants, so
exhaustive Rust matches must handle them. Existing CLI contracts are unchanged.

The Config oracle runs with closed stdin and only reviewed local paths/options.
Two equivalent disposable trees expand absolute case tokens for native/container
coordinates. Every path and list entry is preflighted, and both trees are checked
for mutation. This fixes an initial harness rejection of native absolute list
paths in the container without weakening path guards. Raw exception/usage text
remains available, with first-line/code parity compared for reviewed failures.

Two initial native tests failed. All 224 oracle observations passed before native
implementation; the scaffold mismatched 72/224. Native implementation then matched
224/224. Thirty-six new compact cases cover inputs and XML option integration.
Native tests add rollback, byte/count limits, non-regular lists, unsupported
contexts, protection and Unix raw-byte/symlink behavior. No stdin content or
unprivileged permission parity is claimed. Evidence is retained compactly in
compatibility/baselines/argument-settings.json.

Next: XML file directives/default selection and remaining CLI/config integration.
Native stdin content handling, pattern execution, tokenization and analysis remain
pending. No dependency, upstream pin or performance claim changed.
