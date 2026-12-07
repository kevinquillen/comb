# Local XML include/config fixtures

Eight original compact topologies run in both modes. The oracle calls the pinned
Ruleset::processRuleset method with temporary fixture_value config data and no
Ruleset constructor/sniff registration. Preflight rejects executable directives,
other config keys, DTDs, overrides, and paths outside each disposable case before
upstream code runs. No extension PHP is supplied or executed.

The comparison observes ordered visited paths relative to the case and one raw
effective string value. It covers parent-over-child precedence, same-level last
value, siblings, repeated visits, nested relative paths, directory rulesets,
mode filters, spaces, and Unicode. It does not establish full ruleset, sniff,
runtime-config side-effect, property, argument, or CLI diagnostic parity.

Native unit tests additionally check cycles, missing files, symlink identity,
unsupported active directives, inactive directives, and repeated-visit limits.
Those checks are not claimed as differential error-message parity. In particular,
the suite does not feed recursive cycles to upstream's unbounded recursion.

Run cargo xtask parity --suite xml-includes, optionally with --oracle-only, on
Linux after pinned oracle setup. Full captures and copied files remain ignored
under .artifacts/. Only reviewed compact summaries are tracked.
