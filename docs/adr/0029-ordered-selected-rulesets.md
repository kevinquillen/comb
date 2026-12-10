# 0029: Resolve the selected root queue before shared XML traversal

Status: accepted for a bounded M1 loading slice. M1 remains incomplete.

Runner first validates selected standards; Ruleset resolves every selected root
before processing XML. Top-level roots then share config/depth/history/property
state and resource budgets. A root's installed_paths change can redirect a nested
reference but cannot replace an already resolved later top-level root. XML standard
args likewise change settings without redirecting the constructor's root queue.
Repeated roots remain repeated visits, and sniff arrays concatenate before registry
deduplication. Display names concatenate only top-level names, retaining empty-name
separator behavior.

includes::plan_selected models validation/resolution and traverses all roots with
one planner state. It returns SelectedPlan paths/name/plan, preserving runtime and
XML provenance. Existing one-root APIs keep their contracts and share initialization
and finalization. startup::load applies the accumulated batches over initialized
settings, after callers choose input capture. Failures return no partial result and
leave initial settings/runtime untouched. Root count is bounded to 256 and selection
bytes to 8 MiB; existing cumulative XML/config/reference/input bounds still apply.
Unsupported home/archive/fd/executable contexts fail explicitly.

Validation preserves an upstream quirk: the canonical installed path must contain
the case-sensitive ruleset.xml substring to qualify directly. An installed marker
symlink to another filename can require cwd fallback validation; construction still
selects the installed target. A Unix native regression and a separate offline pinned
PHP probe verify both false and true validity branches and retained installed target.
No filesystem behavior was normalized away.

The oracle runs the actual Ruleset constructor with a trusted registerSniffs override
that captures state and throws before registration. It never loads inert sniff files
or populates listeners. XML/target confinement preflight precedes construction.
Invalid selections call actual Runner::init only when its initial standard check
is guaranteed to throw before later initialization. Full exceptions stay in raw
observations; only the first diagnostic line is compared. Shared-helper hashes are
recorded alongside each adapter hash. Native plans do not register autoload paths;
namespace metadata stays in the source model for later registry integration.

Sixteen raw-plan and ten settings layouts were added first. Oracle-only passed
378/520 observations; old native code mismatched 32/378 and 14/520. Selected loading
matches both suites. Native tests cover pre-resolved named roots, shared settings,
repeated sniff selections, immutable input, validation order, invalid XML/extensions,
limits, cycles, symlinks and actual PHP-free CLI processing.

CLI nonterminal requests now capture Unix stdin after constructor validation and
before loading XML/file defaults. Windows retains the upstream constructor input
bypass. Interactive explicit input fails clearly rather than being approximated.
After metadata loading the CLI still returns unavailable native analysis; no empty
plan or selected PHP file is reported as a successful lint. Bundled runtime XML is
not packaged yet, so development/package layouts need configured XML or an explicit
project/path selection. No implicit oracle checkout or PHP fallback is used.

No dependency, pin, upstream fixture, benchmark or speed claim changes. Remaining
M1 work: CLI/config options and effects, report destinations, diagnostic/platform
gaps and milestone audit. Registration, listeners and analysis remain M3-M4 work.

The first PR run exposed macOS device polling through a real process with stdin
redirected to /dev/null. Apple documents [poll's device limitation](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/poll.2.html).
The input helper now recognizes null-device EOF on macOS only after safely
duplicating the borrowed descriptor and verifying character-device identity against
/dev/null. Other invalid/device errors remain errors. No unsafe code, dependency,
readiness bypass for arbitrary devices, or test skip was introduced. A Unix test
verifies both implicit and explicit request state at null-device EOF; process
assertions now include stderr so future platform failures expose their cause.
