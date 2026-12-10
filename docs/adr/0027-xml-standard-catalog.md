# 0027: Capture installed paths for lazy XML standard assignment

Status: accepted for a bounded M1 configuration integration slice. M1 remains incomplete.

Pinned Config's standards setter enumerates installed names each time a nonempty
standard option is reached. Ruleset selects arguments before includes but applies
them after includes with the document directory as cwd. XML installed_paths changes
and runtime protection can therefore affect casing differently across batches.
Using final runtime config for all batches or the constructor catalog would lose
that behavior. A bare installed path uses batch cwd; dot paths use installation.

ArgumentBatch now captures StandardContext after includes/exclusions. Registry
settings use shared immutable strings, avoiding repeated large config copies.
The snapshot contains config text, not a frozen filesystem catalog. During
apply_plan_from, each reached nonempty standard assignment refreshes names through
the existing installed_paths, installed_names and Settings catalog logic. Unknown
names, duplicates, raw bytes and last-nonempty precedence remain unchanged.
No selected XML, sniff or PHP is loaded by name selection.

Catalog work stays in argv order. Earlier validation errors, suppressed file
defaults and empty standard values avoid enumeration. File eligibility still
precedes the current batch, file mode flags remain ignored, and standard arguments
retain XML depth/mode selection. Initial Settings remain unchanged on any error.
Unsupported home/archive/NUL path contexts fail explicitly; enumeration has a typed
chained error. Path entry count and resolved root bytes are bounded before catalog
allocation; existing 100,000-entry/8 MiB enumeration/catalog bounds still apply.

Twenty settings layouts and four raw-plan layouts were added before implementation.
Oracle-only passed 460 and 346 observations. The old planner failed 40/460 and
8/346. The new implementation matches both suites. The settings observer now
admits reviewed installed_paths config/runtime inputs, verifies confinement before
protection, restores CLI/input state before XML planning, and supplies equivalent
host/container XML paths. No upstream source or fixture was changed. Raw-plan
observations still capture argv without applying values; effective casing belongs
to settings observations.

Native tests additionally verify sibling snapshots independently of final data,
bare versus installation-relative roots, lazy validation order, conditional
suppression, transactional catalog errors and entry limits. Existing unsupported
standard expectations were replaced with unsupported sniff-selection expectations;
standard acceptance and retained executable/report/runtime rejection are explicit.

No dependency, oracle pin, native PHP or performance claim changes. Next: complete
CLI/project constructor assembly, report destinations and remaining M1 option/error
gates. Native linting still requires tokenization, engine and sniffs in M2-M4.
