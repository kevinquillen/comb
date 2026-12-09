# Literal persistent configuration data fixtures

The 22 original cases contain only hex-encoded keys/values, ordered updates and
nullable deletion requests. No PHP fixture is evaluated or included. The trusted
oracle constructs arrays from those bytes, applies real temporary Config setters,
and observes ordered values plus the exact Config writer wrapper/var_export
format. Reviewed final entries are checked before any native comparison.

The oracle exports initial literal input in the long array or short bracket form.
Native parsing consumes those same bytes, applies operations, compares final
ordered entries and exact serialized bytes, then parses its output again. Cases
cover numeric/string key identity, replacement/deletion/reinsertion order, empty
keys/values, quotes, backslashes, NUL concatenations, arbitrary bytes, line endings,
Unicode and PHP-looking inert string values. This is a codec/data observation in
PHPCS mode, not CLI output, config-file execution, autoloading or persistence parity.

`cargo xtask parity --suite persistent-data [--oracle-only]` requires Linux Docker
and the unchanged pin. Raw captures, source/executable hashes and fixture bytes go
to ignored artifacts; tracked evidence is compact. The oracle reads no user config
and writes no upstream or user files. Native unit tests cover executable syntax,
malformed/truncated documents, offsets, bounds and unchanged data after failures.

The supported grammar is one phpCodeSnifferConfig assignment to a string-valued
literal array with explicit string/canonical signed 64-bit integer keys. It admits
single-quoted strings, literal concatenations and the precise NUL token emitted
by var_export. Executable PHP, interpolation, comments, scalar/nested values,
alternate assignments and trailing statements fail explicitly. This restricted
reader follows the project's prohibition on native PHP execution; it never silently
ignores unsupported code. Limits are 8 MiB source/data/encoded output and 100,000
keys/parsed entries. This phase performs no disk loading, writing or config discovery.
