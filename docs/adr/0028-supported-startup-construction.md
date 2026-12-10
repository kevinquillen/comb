# 0028: Compose supported Config construction before ruleset loading

Status: accepted for a bounded M1 startup integration slice. M1 remains incomplete.

Pinned Config constructs in this order: restore stored defaults, process argv with
runtime protection, discover project XML only when no standard option was supplied,
then inspect/capture stdin. Ruleset loading is a later phase. Runtime changes affect
future standard assignments but do not restore previously initialized defaults or
recanonicalize earlier selections. Even an empty standard option suppresses discovery.

startup::initialize composes the existing Settings, Runtime, installed-name and
discovery implementations. Runtime tokens split argv into ordered transactional
segments; runtime parameter tokens are consumed as data. Each reached nonempty
standard assignment enumerates current runtime paths lazily. XML and constructor
application share that lazy callback and raw-path enumeration helper. Project
selection returns one physical-cwd-based path without splitting commas in its name.
No project XML is parsed. Startup returns settings, runtime protection and source
as one result, leaving loaded data/cwd/environment unchanged and writing no files.

Callers explicitly choose the existing nonterminal stdin capture boundary after
successful initialization, then pass returned settings and runtime into XML planning
and batch application. This keeps input timing and platform availability explicit.
Native CLI nonterminal analysis requests now validate supported constructor options
and targets before returning the unavailable-analysis error. They deliberately stop
before capturing stdin or loading XML. Existing help/version/persistent command
routing remains intact; no full terminal/CLI or analysis parity is claimed.

Twenty constructor layouts were added to the differential settings probe without
its injected standard option. The real Config constructor passed all 500 oracle
observations; old native code mismatched 22. A strengthened XML continuation layout
then found two mode differences because the native observation helper rebuilt runtime
from loaded defaults rather than carrying the constructor result. Passing both state
objects through the handoff fixed that integration gap. Historical records retain
original suite hashes. Final observations use the strengthened test and match fully.
No assertion weakening or upstream source/fixture change.

Native tests cover project paths with commas/spaces/Unicode, explicit empty options,
runtime catalog timing, protection continuation, unchanged restored settings,
validation ordering, limits and PHP-free actual process behavior. A public doctest
shows project selection with intentionally unparsed marker bytes. Unix raw path bytes
are preserved; other platforms reject unrepresentable path tokens. Existing bounds
and typed errors apply. Unsupported executable/extension options still fail closed.

No dependency, oracle pin, benchmark or speed claim changes. Next: ordered selected
ruleset loading and complete remaining CLI/startup composition, report destinations
and option/error gates. M1 remains incomplete; native linting still requires M2-M4.
