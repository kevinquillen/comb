# Maintaining project status

[Project status](status.md) is generated from
[the manifest](../compatibility/manifest.json) and
[the M1 checklist](../compatibility/m1-exit-checklist.json). Keep active summaries
current there. Dated baselines, ADR checkpoints and session history remain evidence
of their original scope; they are not current passing claims.

## Updating a slice

1. Review the changed implementation and fixtures against the manifest's active
   deviations, checklist acceptance criteria and milestone dependencies. Update
   those records and any affected overview or next-action text. Do not simply
   refresh a fingerprint to bypass this review.
2. Run the applicable correctness/documentation gates and retain actual results.
   Update the checklist's retained checkpoint only when selecting a real evidence
   record, with its digest, comparison/mismatch counts and recorded test counts.
   A tooling-only test run does not replace a linter parity checkpoint. Preserve
   known failures, unimplemented gates and approved differences.
3. Close an item only with a `completion` object containing a nonempty `resolution`
   and an `evidence` list of repository-relative files. Closing an item does not
   promote the milestone. Any overall completion still needs its explicit review
   and complete acceptance gate.
4. Refresh coverage when feature bookkeeping changes, then review and check status:

```sh
cargo xtask coverage
cargo xtask status --review
cargo xtask status --check
```

Commit the reviewed inputs, `compatibility/status-review.json` and generated page
together. Later changes to review inputs require another review before the check
passes. Branch names, Git commits and build timestamps are not freshness inputs;
merging unchanged content does not invalidate a review.

## What the commands verify

`cargo xtask status --check` never writes. It validates the upstream pin, CLI
inventory/counts, acceptance items, references, recorded checkpoint digest/counts,
reviewed input bytes and generated page. When a primary CLI dispatch map is
selected, its inventory, modes, fixture IDs and step references are also checked.
Upstream anchors and actual fixture reachability still require source review. CI runs it alongside the coverage check.
Missing review metadata, changed inputs, invalid claims or stale output fail.

`cargo xtask status` repairs the generated page only when its review inputs still
match. It cannot acknowledge source changes. `cargo xtask status --review` is the
explicit acknowledgement after the contributor has reconciled the records. It
validates metadata before recording fingerprints and generating the page; it does
not run tests, approve a compatibility exception or promote a feature/milestone.

Review inputs include tracked and nonignored new files in `crates`, `fixtures`,
`docs`, `compatibility/oracle` and `.github/workflows`, plus the root build/pin/ignore
files, README, manifest, checklist, selected checkpoint and individually referenced
acceptance/evidence files. Git enumeration
excludes ignored local build/editor files. The generated status page and review
record are excluded from their own fingerprints. Historical baseline trees,
`.upstream`, `.artifacts`, `target`, `.git` and ignored local session files are not
recursively scanned. Repository references and inputs must be regular files;
symlinks are rejected rather than followed outside the review scope.

Fingerprints cover exact bytes, including line endings. Repository attributes
disable checkout conversion in the reviewed scopes so the same committed inputs
can be checked on Linux, macOS and Windows. This is metadata portability, not
proof of native/PHP behavior on those platforms.

The check catches mechanical drift and forces review after relevant changes. It
cannot judge whether an arbitrary prose claim is true or whether evidence is
sufficient for a compatibility decision. Semantic review and actual test gates
remain required. The generated page labels retained results as historical and
never treats a successful status check as passing runtime/parity tests.

## Session checkpoints

The ignored local `STATUS.md` should start with the current branch/PR, milestone,
validation results and next action. Keep older entries below a clearly labeled
history section. Refresh the header when starting and finishing a slice, including
the previous PR being merged, and link the tracked generated page/checklist; do not leave an old session header looking current. CI does not
depend on this local file. Public status must remain in tracked metadata and docs.
