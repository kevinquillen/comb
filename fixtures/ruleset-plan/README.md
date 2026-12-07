# Ordered ruleset plan fixtures

Twenty small original layouts run in both PHPCS modes for 40 observations. XML
contents are specified in cases.json; every listed sniff file is generated with
fixed inert text. No PHP fixture source or extension code is supplied.

The oracle calls actual processRuleset on an object created without its
constructor. XML processing, lookup and own-directory expansion run normally;
sniff registration and execution never run. Preflight checks every XML document,
including inactive/unvisited branches, and admits only descriptions, raw fixture
config data, installed_paths and plain rule references. Rule children, executable
directives, Internal.* operations and implicit four-part message filters are
outside this probe. A rule with no ref remains skipped as upstream specifies.
Named targets are checked against every admitted path setting to prevent a
bundled or external standard escaping the disposable fixture.

Comparisons cover ordered visited documents, final sniff paths, final lookup
history, one effective fixture_value, installed roots, and rule-reference visit
order/depth. Rule order comes from actual verbose Processing rule messages sent
to an isolated memory stream; a known two-rule case verifies that this observer
sees both entries. No terminal/status output contaminates the JSON result.
Only known absolute case, workspace and installation roots are normalized.
File order and duplicate occurrences are compared exactly, without sorting.

Cases cover own-sniff priority, category selection, nested/repeated includes,
standard-directory references, history from XML visits and explicit sniff files,
config changes affecting later categories, mode filters, empty directories,
hidden/abstract sniff names and missing ref directives. A mixed bare/absolute
reference case confirms that deduplication happens before canonicalization:
distinct lexical inputs can yield repeated canonical paths. An XML file inside
a Sniffs directory is inspected by preflight but not parsed by the real scanner.

Native tests additionally cover source origins, per-rule new-sniff differences,
unsupported operations, missing-reference errors and cycles. These are not claims
of differential property/override or CLI error parity. Directory/read/selection
bounds fail the whole plan rather than returning partial work. The plan retains
original XML bytes and is not an executable native rule registry.

Run cargo xtask parity --suite ruleset-plan, optionally with --oracle-only, after
pinned oracle setup on Linux. Raw workspaces/process captures remain ignored in
.artifacts/. Only compact fixture definitions and reviewed summaries are tracked.
