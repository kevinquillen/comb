# 0007: Apply installed paths in isolated traversal state

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

The pinned Standards::getInstalledStandardPaths always prepends src/Standards
under the PHPCS installation. It splits the installed_paths string on commas,
retaining whitespace, duplicates and empty entries. Only dot-prefixed entries are
canonicalized relative to the installation; unresolved dot entries disappear.
Non-dot entries remain lexical, even when missing or relative. The new
standards::installed_paths helper exposes this ordering without loading XML/PHP.

resolve_with_installation supplies installation, cwd and initial temporary config
explicitly. Bare roots use that cwd when looking up whole standards; empty roots
follow PHP separator concatenation at the filesystem root. XML assignments are
processed before rules in each document, with shallower values prevailing and
the last equal-depth assignment winning. Accepted path changes stay visible to
later visits, including later references in a parent. References therefore resolve
when traversed, rather than all being located before the first child runs. Each
call owns its state; no process cwd, PHP registry or config file is changed.

The older fixed-root API continues to reject active installed_paths directives;
callers must opt into a context that can interpret them. The initial value is
ordinary temporary config data, not a protected --runtime-set override. CLI config
loading, protected overrides and persistent writes are future work. Autoloader
registration, archive loading, home expansion, cwd-file shadowing, historical
ruleset-directory fallback and sniff/category expansion remain unsupported.
No sniff can execute merely because its whole standard was located.

The xml-includes suite now has 37 small original topologies in both modes and
also compares final ordered roots. All 68 observations in the first expansion
passed the oracle before implementation; the native scaffold mismatched 50.
Four initial unit tests failed before implementation. Additional boundary tests
cover explicit cwd, bundled priority, call isolation and unsupported roots.
The final expansion adds empty initial data, bare cwd roots and a shallower
assignment after a deeper one. Oracle preflight validates fixture XML, config
roots and all possible named targets before invoking processRuleset without its
constructor. Fixtures cannot supply extension code. Upstream remains unchanged.

This proves scoped traversal and path-list behavior on the pinned Linux oracle.
It does not prove full config, autoloader, CLI error or platform parity. Raw runs
remain ignored, with reviewed compact summaries recorded in the manifest. No
performance claim, dependency change or upstream pin refresh is involved.
Next: category/sniff reference expansion, then argument and property precedence.
