# 0025: Apply XML report and encoding selections through shared settings

Status: accepted for a bounded M1 configuration slice. M1 remains incomplete.

The XML planner admits report and encoding arguments and passive file-default
options. Existing argument depth selection and deferred Config batches are reused;
settings::apply_plan_from delegates to the same Settings::apply logic as CLI.
No second implementation of value coercion or option protection is introduced.

Parent arguments are selected before includes, filtering matching child arguments.
Batches apply after includes. File defaults do not participate in argument depth
filtering: when eligible, a child's file option can establish first-value protection
before the parent's argument applies. Each batch appends eligible file tokens after
ordinary arguments. Prior target files suppress defaults; file mode flags remain
ignored. Missing values are deferred Config errors, conditional on file eligibility.

CLI report/encoding values, including empty values, remain protected. Stored
restored defaults remain overridable, while performance timing stays enabled after
report replacement. Report keys preserve PHP integer/string identity and raw bytes;
encoding folds ASCII case without validation or transcoding. XML mode filters,
repeated arguments, equal-depth siblings and deeper exclusion visits use existing
selection rules. Reports remain metadata with null destinations.

Twenty settings layouts and four raw-plan layouts were added before implementation.
Both oracle-only suites passed. The old planner failed 40/420 settings observations
and 8/306 plan observations. Admitting the reviewed passive options through the
planner yielded zero mismatches in both suites. Three new native tests initially
failed at planning and now cover ordering/origins, restored versus protected values,
transactional errors and retained rejection of unsupported operations.

XML standard selection remains unsupported: its casing depends on installed names
at the time of each assignment, including XML installed_paths changes during
traversal. A fixed constructor catalog would silently produce incorrect results.
Runtime protection, complete project/constructor assembly, report destinations,
report rendering, encoding conversion and native linting remain separate gates.
No dependency, oracle pin, upstream fixture, native PHP or performance claim changes.
