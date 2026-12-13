# ADR 0055: Development catalog acceptance

Status: Accepted

## Context

M1-05 requires a pinned, licensed development XML layout independent of the
ignored oracle checkout, verification of named/default/project/configured-root
discovery and installed listings, and a clear boundary from M8 distribution.
ADR 0052 established the layout but left its compound acceptance review open.

The checklist separately assigns filesystem/startup failures to M1-03, platform
oracle acceptance to M1-04, registry/dispatch to M3 and executable sniffs to M4.
Those requirements remain open under their existing owners. The M1-05 acceptance
criteria are unchanged by this review.

## Evidence

The retained catalog contains the seven unchanged pinned rulesets, source hashes
and complete BSD-3-Clause notice. dev-catalog prepares/checks the default Cargo
target/src/Standards layout without PHP, Docker, network access or an upstream
checkout. Existing regressions cover equal/repeated preparation, read-only checks,
conflicts, preserved configuration and Unix symlink rejection.

Native tests locate every retained standard and the PSR12 default. The added
compound regression loads actual configured third-party XML, observes its argument
settings/display name, discovers nearer project XML, and verifies an explicit
case-normalized standard override. It uses an isolated materialized installation
with installation-relative configured roots and preserves input/data bytes.

Four additional constructor/selected-XML layouts match the pinned oracle in both
modes. They independently verify external defaults, explicit named selection,
project precedence and explicit-over-project selection, including effective XML
arguments. Existing bundled/third-party informational comparisons and all seven
structural XML imports remain retained evidence. No native mismatch was invented
for already working behavior.

Both debug and release binaries list the same six ordinary installed names in
the actual default layout. Four additional isolated profile/mode checks run with
no PHP on PATH and no upstream checkout in the installation. Catalog bytes remain
unchanged, no config is created there, and existing default-layout config is
unchanged. Generic remains retained but excluded from the ordinary listing.
The release build is a local smoke check, not a release or distribution pipeline.

The unchanged production implementation also passed the native Linux/macOS/Windows
jobs in PRs #64 and #66, including catalog preparation/checking and portable listing
regressions. The new compound regression remains part of the normal native CI
matrix. This is native test coverage, not a claim of platform-native PHP oracle
equivalence.

Compact command observations, profile binary/source digests, criteria-to-evidence
mapping and verification receipts are retained in
[development-catalog-acceptance.json](../../compatibility/baselines/development-catalog-acceptance.json).

## Resolution

Mark M1-05 complete for its stated development catalog/layout/discovery contract.
Do not promote the seven standards' feature statuses or claim native linting.
The full M1 milestone remains incomplete; M1-01 through M1-04, M1-06 and M1-07
still require their own acceptance evidence. Broad filesystem/platform failures,
registration and distribution remain with the owners above. Custom target
layouts, Composer launchers, archives, signatures and cross-target distribution
are not introduced by this verification-only slice.
