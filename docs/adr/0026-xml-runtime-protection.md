# 0026: Carry runtime protection through XML configuration and lookup

Status: accepted for a bounded M1 library integration slice. M1 remains incomplete.

Pinned Ruleset::processRuleset selects config directives by depth before includes.
It records the selected depth even when Config::setConfigData rejects the assignment
because --runtime-set previously protected the key. Installed standard lookup uses
the actual config data, so a blocked XML value must not redirect later references.

includes::plan_with_runtime clones an initialized Runtime snapshot, applies
XML configs through its existing protection logic, and returns final data and
protection history in Plan.runtime. Resolution.configs retains depth-selected XML
source declarations, including rejected values. Callers must use runtime data for
effective values rather than reconstructing it from those declarations. Existing
plan supplies an unprotected installed_paths value through the same entry point.
No process cwd/environment, initial runtime, source file or persistent config changes.

Accepted XML installed_paths assignments update the traversal registry; protected
ones do not. Selected XML depth history remains independent of Runtime protection.
Config updates do not restore previously initialized settings. Settings argument
application and complete CLI startup composition remain separate operations.

Effective config data uses existing 8 MiB/100,000-entry bounds in addition to XML
traversal limits. Config resource failures have a typed chained error. All planning
failures return no partial plan and leave input runtime untouched. Arbitrary config
bytes remain data; installed paths in this planner must be UTF-8 and unsupported
path/extension operations continue to fail explicitly. Other APIs' raw Unix path
support does not imply equivalent byte support in this traversal API.

Sixteen differential layouts were added before implementation. The oracle applies
reviewed runtime-set initialization through actual Config parsing, then invokes
actual processRuleset without registration or execution. It resets static data per
case and checks every runtime path before enabling protection. An initial generated
XML path used a host absolute location, which the container confinement guard
correctly rejected. Using the existing installation-relative placeholder fixed
fixture equivalence without weakening confinement. Oracle-only then passed all
338 observations; the old native planner mismatched 30. The runtime-aware planner
matches all 338. Three native tests cover provenance versus effective values,
protected lookup, protection continuation, malformed paths, limits and rollback.

No dependency, pin or upstream source/fixture changes, native PHP, report rendering
or benchmark claim. Next: standard catalog changes during XML traversal and complete
startup composition, followed by report destinations and remaining M1 gates.
