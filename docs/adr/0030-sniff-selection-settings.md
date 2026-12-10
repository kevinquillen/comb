# ADR 0030: Sniff selection settings and registration metadata

Status: Accepted

## Context

Pinned PHPCS 4.0.4 parses --sniffs and --exclude before registration. These lists
also occur in XML arguments and conditional file defaults. Their syntax validation
counts dots rather than validating identifiers or installed rule availability.
Ruleset construction snapshots CLI lists before XML and clears both snapshots
when the final cache setting is enabled. Native registration remains unimplemented.

## Decision

Model ordered raw-byte lists in Settings and a separate RegistrationSelection in
startup::Loaded. Follow PHP falsey filtering before trimming, ASCII case-insensitive
deduplication preserving the first spelling, and first-successful-value protection.
Return typed errors containing all ordered problems and suggested three-part codes.
Render raw diagnostic bytes with command-specific short usage and platform line
endings. Display is a separate lossy UTF-8 convenience for text consumers.

Convert initial lists to lowercase class keys at the registration boundary and
deduplicate class-key collisions. Clear these keys only after XML settings finish
when cache is enabled. Keep the selected sniff file plan unchanged. No PHP is
invoked by native parsing or construction, and no rule availability is implied.

Reuse the existing 8 MiB argument bound and cap each list at 100,000 nonempty,
nonzero candidates. Settings applications remain transactional on any failure.

## Evidence

The pinned oracle passes the expanded corpora. Before implementation, native
comparisons failed 66/586 settings, 8/386 plan and 12/170 command observations.
Final focused runs pass all 1,545 observations across nine suites. Compact records
and provenance are linked from manifest.m1_sniff_selection_settings; raw captures
remain ignored. Native tests cover resource boundaries, rollback, raw invalid
UTF-8 diagnostic bytes and snapshot/class-key collisions. Linux workspace tests
pass 176 unit/integration tests and 16 doctests; format, Clippy and Rustdoc pass.

## Consequences

Supported informational/config prefixes can parse these options without analysis.
Actual registration, restriction/exclusion application, listener dispatch and
analysis remain pending. Remaining CLI/config effects, report destinations and
the M1 audit are separate work. Full parity remains explicitly blocked. This
slice makes no benchmark or ecosystem compatibility claim.
