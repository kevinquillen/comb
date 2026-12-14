# ADR 0060: Use a reviewed byte lexer beneath PHPCS adaptation

Status: Accepted, 2026-12-13

## Decision

Use the raw lexer from Mago syntax 1.40.0 through a small safe Rust wrapper in
`comb-tokenizer`. Pin direct syntax, syntax-core and database dependencies to
exact 1.40.0 versions and retain the resolved graph in Cargo.lock. The reviewed
published syntax source matches immutable upstream commit
`4b41338d712ce37cbea4a2da3b913ac945a8ac8b`.

This version supports the existing Rust 1.96 toolchain. The current 1.66.2 release
requires Rust 1.100; changing the project toolchain is unnecessary for this slice.
Select Mago's MIT license option and retain its complete notice in
[MAGO-1.40-MIT.txt](../../compatibility/licenses/MAGO-1.40-MIT.txt).
The locked dependency license receipt records archive checksums, declared license
expressions and available license-file hashes. This is a source/license review,
not a formal security audit or complete distribution SBOM.

Use `Input::new(FileId::zero(), &[u8])`, not a file-loading convenience API that
could convert invalid UTF-8. No database, watcher, parser or analyzer is created.
Their implementation dependencies still enter the build graph. Compatible
allocator, php-version and text-edit packages resolve to 1.43.0; exact versions
are recorded rather than assuming every Mago package is 1.40.0. Existing libc
and syn move to versions required by the new transitive graph; unrelated anyhow
and indexmap versions are retained.

## Boundary and safety

The wrapper borrows immutable source, returns typed raw kinds and half-open
original-byte spans, and verifies every token against the source. Gaps, overlaps,
changed bytes, incomplete coverage, oversized input, lexical errors and output
vector allocation failures return errors without a partial stream. A defensive
token-count bound catches repeated returned tokens. It cannot interrupt an
infinite loop inside a backend call. Short tags were initially disabled based on
an incorrect assumption about the oracle environment. The file/rule integration
oracle exposed `short_open_tag=1`; a failing regression now requires enabled short
tags. The original 22-source checks contained no short-tag input and did not cover
that setting. Syntax errors identify byte offsets and display offending
bytes as hex, retaining the underlying typed cause separately.

The wrapper contains no unsafe Rust. The dependency has guarded unchecked input
access and EOF unreachable paths; these were reviewed but remain third-party
unsafe code. Compiler/version checks and local build-script process uses were
reviewed before compilation. No PHP process or source execution is involved.
Rust allocation failure inside the backend remains subject to the normal runtime
allocation policy; the wrapper does not claim recovery from every allocation.

## Evidence and limits

All 22 original oracle seed sources reconstruct exactly through the native raw
layer, including CRLF, tabs, BOM, invalid UTF-8, interpolation and incomplete PHP.
Boundary tests cover every one-byte PHP suffix, literal truncations and typed
errors. A process test runs the raw dump with empty PATH and confirms that source
which writes a file is treated only as bytes. These checks are not PHPCS token
comparisons and do not establish unrestricted PHP support or safety for all input.

PHPCS combines open-tag whitespace, splits comments/newlines, collapses some
interpolated strings, reclassifies token kinds, expands visual tabs, handles
annotations and creates scope/parenthesis/attribute relationships. Those adapters
and maps are still missing. Its depth exception belongs to mapping, not the raw
lexer. `parity --suite tokenizer` remains blocked, and no rule, diagnostic, fix,
native linting or performance claim follows from this raw layer.

The next work is PHPCS adaptation driven by the actual oracle, then the first
dependency-complete rule through the XML, serial engine and diagnostic path.
M1 and M2 acceptance both remain incomplete.

## Reviewed sources

- [Pinned Mago workspace](https://github.com/carthage-software/mago/blob/4b41338d712ce37cbea4a2da3b913ac945a8ac8b/Cargo.toml)
- [Raw lexer](https://github.com/carthage-software/mago/blob/4b41338d712ce37cbea4a2da3b913ac945a8ac8b/crates/syntax/src/lexer/mod.rs)
- [MIT license](https://github.com/carthage-software/mago/blob/4b41338d712ce37cbea4a2da3b913ac945a8ac8b/LICENSE-MIT)
