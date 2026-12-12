# Compatibility summaries

This directory contains reviewed summaries, not generated run trees. The oracle
remains PHPCS 4.0.4 at `bbdc3d0532623e21838b7041a4364383a8126f96`,
with PHP 8.5.12. Fixtures and selected unmodified oracle snapshots live under
`fixtures/`; they remain sufficient for native unit and snapshot tests.

| Tracked record | Contents |
| --- | --- |
| [cli-info.json](cli-info.json) | Historical informational CLI counts, failures, suite and binary hashes |
| [config-commands.json](config-commands.json) | Native command output/status and persisted bytes, failing baseline and provenance hashes |
| [persistent-data.json](persistent-data.json) | Literal config data, exact writer bytes, failing baseline and provenance hashes |
| [config-discovery.json](config-discovery.json) | Structural selection results, failing baseline, runner and adapter hashes |
| [xml-model.json](xml-model.json) | Ordered unresolved XML input, mode predicates, malformed rejection, and failing baselines |
| [xml-includes.json](xml-includes.json) | Local include traversal and raw config precedence, with failing baseline |
| [phase-zero.json](phase-zero.json) | Upstream tests, exact recorded skip details, inventory/CLI captures, earlier failures |
| [oracle-benchmark.json](oracle-benchmark.json) | Original timing samples, summaries, environment and controller provenance |
| [oracle-benchmark-samples.csv](oracle-benchmark-samples.csv) | Unmodified final benchmark timing CSV, including warmups and output hashes |

Each JSON record identifies runs under `runs`, keyed by their original run IDs.
Manifest references use JSON Pointers into these records. Summary counts and
hashes were extracted from existing captures; compaction did not rerun tests or
invent results. Original context/summary hashes and a deterministic capture-tree
digest identify the retained raw evidence. Per-run JSON documents the digest
contract. A digest identifies evidence; it cannot reconstruct missing output.

## Raw capture policy

All xtask oracle, parity, inventory, and benchmark commands write full captures
to ignored `.artifacts/<run-id>/`. This includes unchanged stdout/stderr,
process metadata, copied workspaces, and full benchmark reports. CI archives that
tree as a gzip-compressed tar artifact on success or failure, retaining it for
14 days. The tar archive preserves hidden files and symlinks.

Historical raw directories were moved locally into `.artifacts/` without deleting
their bytes. Captured command arguments still describe their original run paths.
These local files are not included in a fresh checkout, and historical Git
commits retain their original captures. Fresh runs produce new evidence; they
do not recreate the exact historical processes or timings.

Do not commit generated run trees, repeated inventory/help exports, or copied
workspaces. Promote only reviewed compact summaries and small regression inputs
or oracle snapshots. Keep complete raw samples and provenance locally or in
artifacts when measuring performance or investigating mismatches. Future summary
promotion is deliberate; ordinary test runs never modify these tracked summaries.

## Recorded behavior and limits

The initial CLI oracle validated 76 cases. Native stubs then mismatched all 76;
the implementation matched all 76. Expanded boundary and regression runs each
matched 86 comparisons. These cover closed-stdin Linux informational requests
and unknown-option errors, not analysis or complete CLI parity.

Discovery validated 22 oracle cases, recorded 22 native stub mismatches, then
matched all 22 cases. This observes ordered standards and fixture-relative
selected paths from resolved option inputs. XML interpretation, persistent
configuration, unprivileged permissions, network filesystems, and real
Windows/macOS PHP differential execution remain pending.

The final upstream primary suite passed 4,176 of 4,184 tests with 8 skips.
CBF passed 81 of 82 with 1 skip; all 27 Bash end-to-end tests passed. PHPUnit
deprecations and exact skip details remain in the summary and local raw captures.
Upstream suite success does not establish native parity.

The final upstream-only benchmark scanned 265 production PHP files totaling
2,303,597 bytes under PSR12, one worker, no application cache, and quiet JSON.
Its 15 measurements followed 3 warmups. Median was 4,010,193,249 ns and
nearest-rank p95 was 4,117,637,257 ns. It observed 1,232 errors, 321 warnings,
and 1,232 fixable violations, with exit 3 throughout.

Timing covers PHP child spawn through exit and output close; Docker startup is
outside each sample. CPU and process-tree RSS were unavailable. All timing
samples, including superseded successful runs, remain in the JSON; the final
CSV is also retained. These developer-workstation measurements establish no
native speedup, paired comparison, or completed milestone.

The later [read-only configuration acceptance record](config-permission-acceptance.json)
retains scoped Linux permission evidence. The Config command oracle runs under the
host UID/GID; preflight requires actual write-open denial. Native read-only config
behavior already matched PHPCS. This is separate from the earlier unverified
permission boundary and does not cover unreadable configs, inaccessible parents,
ACLs, arbitrary filesystem errors or live macOS/Windows PHP execution.

[XML startup compatibility evidence](xml-startup-compatibility.json) records the
root xsi URI and explicit-cwd include fixes, their failing baselines, and final
focused suite summaries with provenance. The structural oracle compares ordinary
PHPCS-visible fields; metadata/source spans have separate native assertions.
No full libxml, filesystem, platform or native-analysis parity is implied.
