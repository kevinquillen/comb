# Local XML include/config fixtures

Thirty-seven original compact topologies run in both modes. The oracle calls
the pinned Ruleset::processRuleset method with temporary fixture_value data and no
Ruleset constructor/sniff registration. Preflight rejects executable directives,
config keys other than fixture_value and installed_paths, DTDs, overrides, and
references outside each disposable case before upstream code runs. No extension PHP is supplied or executed.

The comparison observes ordered visited paths relative to the case and one raw
effective string value, plus the final ordered installed roots. It covers
parent-over-child precedence, same-level last value, siblings, repeated visits, nested relative paths, directory rulesets,
mode filters, spaces, Unicode, and fixed-root whole-standard lookup. Named cases
supply controlled installed_paths to the oracle and equivalent installation
contexts to Rust. They cover direct/collection roots, root order, missing/invalid
candidates,
directory-child precedence, nested and repeated named visits, and slash names.
XML display names intentionally differ from directory names. Additional cases
cover null/empty settings, comma splitting, duplicates, whitespace, dot paths,
missing dot paths, file candidates, bare cwd roots, XML config-before-rule order,
parent/child and sibling precedence, later references observing child changes,
and mode filters. Dot paths use the installation rather than the XML directory.

The default root is included and reported first. Native unit tests separately
check a collision with a synthetic bundled standard; the oracle checkout is never
modified. Initial config data is temporary and can be overwritten by XML; this
suite does not exercise protected --runtime-set overrides. @REL@ in XML sources
expands to an installation-relative disposable case path; @CASE@ in initial_paths
expands to the process-specific absolute case path. Comparisons normalize only
those absolute roots to @CASE@ and @INSTALL@. No source bytes are normalized.
Preflight validates all XML and config roots, including inactive branches, then
checks named references against every admitted setting. No extension PHP exists
in the fixture workspace. The oracle may register autoloader search paths but
never loads sniff or extension code. Native resolution does not register PHP
autoloaders or modify persistent config. This suite does not establish full
ruleset, sniff, runtime side-effect, property, argument, or CLI diagnostic parity.

Native unit tests additionally check cycles, missing files, symlink identity,
unsupported active directives, inactive directives, and repeated-visit limits.
Those checks are not claimed as differential error-message parity. In particular,
the suite does not feed recursive cycles to upstream's unbounded recursion.

Run cargo xtask parity --suite xml-includes, optionally with --oracle-only, on
Linux after pinned oracle setup. Full captures and copied files remain ignored
under .artifacts/. Only reviewed compact summaries are tracked.
