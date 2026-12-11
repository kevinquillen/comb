# ADR 0039: PHP INI behavior in native mode

Status: Accepted on 2026-12-11; user selected Option A

## Context

Pinned PHPCS/PHPCBF Config handles -d by consuming the following argv token,
splitting on equals signs, defaulting a missing value to 1, then calling PHP's
ini_get/ini_set. Unknown/unavailable directives are ignored upstream. An immutable
setting with the same current value succeeds; a different value fails. Additional
equals-separated pieces are discarded. XML ini directives generate the same -d
calls through Ruleset::processRuleset, with existing ordering and mode selection.

IniSetTest covers mutable values, optional-extension availability, unknown keys
and immutable directives. The actual registry, defaults and supported mutations
belong to the PHP build, extensions and process environment. They are not a set
of PHPCS-owned configuration fields like severity or report width.

Native Comb currently rejects -d and XML ini operations explicitly. Its project
contract prohibits invoking PHP for native execution and prohibits silently
skipping unsupported behavior. This decision retains the existing runtime
behavior. It does not mark M1 or the remaining CLI feature complete.

## Verified examples

A read-only, network-disabled pinned PHP process ran seven Config probes before
version, without analysis or persistent writes. Only precision, expose_php and a
known nonexistent name were examined. Native probes preserve current failures.

| Input after -d | Pinned observation |
| --- | --- |
| precision=14 | Current value retained; exit 0 |
| precision=10 | precision changes from 14 to 10; exit 0 |
| precision | precision becomes 1; exit 0 |
| precision=10=20 | precision becomes 10; exit 0 |
| some.ini_which_doesnt_exist=1234 | Unknown setting ignored; exit 0 |
| expose_php=1 | Unchanged immutable value accepted; exit 0 |
| expose_php=0 | Immutable change rejected; exit 16 |

Native precision=10 and unknown-name requests currently exit 16 before version.
Those are two known mismatches, not passing parity observations. Compact evidence
and source/binary hashes are in compatibility/baselines/php-ini-policy.json. The
reviewable probe is compatibility/oracle/ini-policy.php. It changes only its own
short-lived PHP process; no user/system PHP configuration is modified. Defaults
above are observed for the pinned image, not portable PHP-default promises.

## Option A: Keep PHP INI explicitly unsupported natively

Keep the existing rejection for -d and XML ini directives. Record an explicit
native compatibility limitation; future explicitly selected PHP compatibility
execution can apply settings in its own PHP process. No automatic fallback or
native PHP dependency is introduced.

This is the recommended starting policy. PHP runtime switches have no automatic
Rust-runtime equivalent. Accepting them as successful metadata would hide effects
that were never applied. Rejection is honest and leaves later native mappings
possible. The limitation still prevents an unrestricted drop-in/core CLI parity
claim. It is not itself permission to mark M1 complete; the acceptance audit and
cross-milestone dependencies remain open.

## Option B: Design specific native mappings first

Identify directives with meaningful native effects, specify those effects and
portable failure semantics, then add differential and resource-effect tests before
implementing each mapping. Reject every unmapped directive explicitly. PHP's dynamic
extension registry and process defaults must not be invented or inferred from a
Rust installation. No PHP is invoked in native execution.

This is additional compatibility/design work, not a promise to emulate arbitrary
PHP runtime state. Even accepting a switch before version does not prove that its
analysis/resource effects are implemented. Full parity claims remain restricted
until observed behavior is reproduced or a deviation is explicitly approved.

## Decision

The user selected Option A on 2026-12-11. Retain explicit native rejection of -d
and XML ini directives, including settings PHP would accept or ignore. This is an
approved compatibility limitation, not implemented INI parity. No runtime behavior
changes in this slice. Specific native mappings can be proposed later with defined
effects and differential tests. An explicit PHP compatibility mode remains future
work; neither automatic fallback nor native PHP execution is authorized.

Existing rulesets containing ini directives will therefore require a deliberate
configuration change or a future explicit compatibility mode to run with Comb.
Silently accepting settings would be more convenient but could misrepresent
resource, encoding or error behavior. Rejection favors observable failure over
apparently successful execution with different semantics.
