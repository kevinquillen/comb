# Configuration discovery fixtures

These are original selection fixtures for the pinned PHPCS 4.0.4 Config
constructor. They contain unavailable rules and deliberately malformed XML:
selection checks file identity, not XML validity or rule execution.

`cases.json` supplies defaults, optional resolved explicit lists, file bytes,
directories, relative symlinks, working directories and expected ordered
selections. Eighteen additional cases supply separated raw `--standard=<value>`
tokens with an ordered installed-name catalog. The oracle verifies that catalog
against actual bundled Standards enumeration; the native selector takes it as
input. New `catalog_roots` cases enumerate that catalog natively from the bundled
root plus ordered case-relative roots. Full CLI parsing remains pending. `@CASE@` in raw
options expands to the disposable case root on each side. The CLI still rejects
analysis and standard options outside the informational prefix.

Raw-option cases verify last-nonempty precedence, explicit empty suppression of
project discovery, default capitalization, PHP trim bytes (including NUL/VT and
excluding form feed), comma entries without individual trimming, empty entries,
duplicates, unknown/Generic names and unresolved relative/absolute paths. Only
ASCII case folds; the first matching catalog spelling wins. Catalog-order and
non-ASCII/raw-byte boundaries have separate native tests. The library rejects
other tokens and bounds combined inputs to 100,000 entries/8 MiB and each split
list to 100,000 entries. These are explicit resource limits, not upstream limits.

Run `cargo xtask parity --suite config-discovery [--oracle-only]` on Linux with
the pinned Docker oracle installed. The runner validates fixture paths and pins,
creates independent case trees, and compares the Rust library with upstream
Config. No XML adapter or sniff executes. Oracle-only mode reports zero native
comparisons. Unexpected oracle output, stderr, status, or native selection fails.

The structural contract consists of ordered names and fixture-relative selected
paths. Raw oracle output and process metadata remain unchanged. Expressing paths
relative to each fixture is part of the oracle adapter's observation contract,
not a transformation of native CLI output. File bytes and symlink text are
checked for mutations; snapshots do not follow symlinks. Full captures go to
ignored `.artifacts/`. CI archives the original suite JSON, capture files, and
symlinks in a tar artifact. Only compact reviewed summaries belong in
`compatibility/baselines/`.

The original 22 cases cover filename and directory precedence, defaults, explicit
overrides and duplicates, empty/malformed files, ignored directories and TOML,
spaces, Unicode, file and working-directory symlinks, and broken symlinks.
Unprivileged permission failures, network filesystems, and actual Windows/macOS
PHP execution remain unverified. Portable library unit tests separately cover
Unicode paths, invalid starting paths, and raw Unix standard bytes. Invalid
UTF-8 filenames are tested when the filesystem permits them; macOS APFS rejects
them with EILSEQ, in which case discovery must return an I/O error.

Twenty-one catalog layouts bring the suite to 61 observations. Catalog cases
observe actual Standards enumeration plus selection, with malformed XML markers,
natural numeric/zero/whitespace ordering, case and Unicode names, hidden standards,
Generic inclusion/exclusion and direct-root behavior, root order, exact duplicates,
case collisions, marker directories and symlinks. `include_generic` is allowed
only for catalog observations without raw standard options, since Config's
standard setter always requests the default catalog excluding Generic children.

The library requires absolute roots. The harness adds the bundled upstream root
on both sides, then resolves reviewed fixture roots. It does not load standard
details or sniff classes. Root paths and scanned entries share a 100,000-entry
limit; their encoded path/name bytes share an 8 MiB limit. Directory enumeration
errors fail explicitly. Missing roots and non-file markers follow upstream
predicates. Natural sorting uses PHP 8.5.12's C-locale byte comparison and preserves
filesystem iteration order for ties. Actual inaccessible-directory boundaries,
filesystem races and non-C locales remain unverified.
