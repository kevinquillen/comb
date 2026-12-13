# ADR 0052: Development standard XML catalog

Status: Accepted

## Context

Native catalog discovery follows the upstream installation/src/Standards layout,
but ordinary Cargo binaries previously had no bundled XML there. Depending on
the ignored oracle checkout at runtime would violate the native execution and
distribution boundaries. Copying the entire upstream tree would also retain
unneeded PHP code and fixtures without implementing their behavior.

## Decision

Retain the seven unchanged pinned standard ruleset.xml files, their BSD-3-Clause
license and a source hash manifest under crates/cli/data/standards. The XML files
total 42,607 bytes. They contain real upstream ruleset references and are not
rewritten into simplified or empty standards.

Add the explicit development command `cargo xtask dev-catalog [--check]`. It
prepares target/src/Standards, the installation root used by the default Cargo
debug/release binaries. It reads retained data and upstream.lock.json without
requiring PHP, Docker, network access or the ignored upstream checkout. It does
not build binaries or install system files. Custom target layouts and release
packaging remain separate work.

Before writing, check all generated parents and files. Identical files remain;
changed files, symlinks and non-directory parents reject without overwriting
user data. Literal configuration and unrelated files remain untouched. Check mode
never writes. Files use exclusive creation; an I/O failure can leave a partial
generated layout that a later call can finish. This is not an atomic installer.

The command installs XML metadata only. There are no PHP sniff files, placeholder
sniffs, autoloaders or schema handlers. Installed-name discovery and selecting a
standard do not establish that its rules can run. Native linting remains
unavailable. Full bundled sniff resolution, registration and execution still
require their native registry/engine implementations; discovery cannot bypass
those execution blockers.

## Verification

The command was initially absent, and the new materialization regressions failed
before implementation. Native tests cover repeat/check behavior, missing and
conflicting paths, preserved configuration, named/default/project selection and
symlink rejection on Unix. A portable real-process regression checks exact
installed-name output with no PHP on PATH.

The XML model oracle parses all seven retained files in both modes, adding 14
structural observations. Three exact informational transactions add six full
command observations: the bundled listing, lowercase selected-name normalization
and an additional configured third-party catalog root. The oracle admission guard
rejects analysis, bootstrap, arbitrary inputs and altered contexts before copying
the retained XML. Both processes' retained files are verified unchanged.

CI prepares and checks the default development catalog on all three native test
platforms. Platform-native oracle equivalence is still a separate requirement.
Compact results/provenance are retained in
[development-standard-catalog.json](../../compatibility/baselines/development-standard-catalog.json).

## Remaining work

This implementation checkpoint left M1-05 partial. The later compound/profile
review in [ADR 0055](0055-development-catalog-acceptance.md) closes its stated
catalog/layout/discovery contract. Broader startup/platform failures and the full
configuration acceptance gate remain open under their owning items. Full standard expansion,
sniff registration and execution depend on later engine/registry work. No release
or Composer pipeline is introduced, and M1 remains incomplete.
