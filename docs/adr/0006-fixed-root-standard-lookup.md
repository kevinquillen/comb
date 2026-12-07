# 0006: Locate whole standards before adding sniff expansion

Status: accepted for a bounded M1 library slice; analysis is still unavailable.

The new standards::locate helper ports the filesystem branch of pinned
Standards::getInstalledStandardPath. Callers supply ordered, already resolved
absolute roots. Names containing a dot return no match immediately. Each root's
same-named child is checked first. Only when that child does not exist may a
root whose basename equals the requested name stand in for it. An existing child
without a ruleset does not activate this fallback; lookup moves to later roots.
The first existing regular ruleset.xml wins and its canonical path is returned.
XML display names are irrelevant, and native filesystem case behavior is kept.
String-style path concatenation preserves the upstream prefix for slash names.

resolve_with_standards connects this lookup to the existing include traversal.
The ordinary resolve entry point continues to use an empty root list. No bundled
root is silently injected; callers must supply it first where applicable. Relative
root contexts fail explicitly. Active installed_paths directives are rejected:
their runtime registry effects have not been ported and cannot be ignored once
named lookup is enabled. Cwd-file shadowing, home expansion, reserved Internal
references, category/sniff IDs, historical-directory fallback, automatic Sniffs
directories and executable/rule overrides remain explicit unsupported cases.
Finding a ruleset path does not establish that its sniffs can execute.

The existing oracle suite now has 20 original cases in both modes. Controlled
installed_paths are supplied temporarily to the real upstream processor; native
tests receive equivalent resolved roots. Preflight still rejects executable
directives, unsupported config keys, and references outside the disposable case.
Fixture names avoid collisions with bundled standards. The suite demonstrates
collection/direct roots, precedence, invalid candidates, nested/repeated named
visits, Unicode, mode flags, and XML names differing from directory names. It
does not validate native installed_paths parsing, bundled-root injection, CLI
case normalization, PHP side effects, archive loading, or full reference parity.

All 40 oracle cases passed before implementation; the old resolver mismatched 23
of 40 observations. Four initial new unit tests also failed before implementation.
Boundary tests then exposed reserved-name and context-validation holes, which
were fixed without weakening assertions. Compact evidence remains tracked; raw
workspaces and process captures stay in ignored artifacts. No dependency or
upstream pin changed. Next work remains sniff/category expansion, argument
precedence, property/array semantics, and eventual CLI integration.
