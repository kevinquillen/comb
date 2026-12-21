# Paused project checkpoint

Recorded 2026-12-20. The user paused implementation to reconsider the product's
scope. Do not resume autonomous development or merging without a new instruction.

## Start here

Read this checkpoint, AGENTS.md, PLAN.md and local STATUS.md before resuming.
PLAN.md still describes the original behavioral PHPCS/PHPCBF port. The discussion
of a different product below did not authorize changing that contract.

Branch: `test/project-token-field-parity`.
Last completed main checkpoint: PR #98, commit
`0295d3341a74d4182a095f18cc61e80d478e5403858c352acf2e5611ee8319d4`.
The current branch has unfinished, uncommitted token-field validation work. No PR
has been opened for that work. Preserve it; do not treat it as merge-ready.

## What works

- XML/configuration handling and a substantial differential oracle harness.
- Mago raw lexical tokenization with bounded PHPCS-compatible token metadata.
- A native lint preview with JSON diagnostics and one directly bound rule:
  `Generic.Files.LineEndings`. See `fixtures/engine/README.md` for invocation.
- Four selected real-project files match complete LineEndings reports: Drupal
  entry and Bytes utility, WordPress silence control, and Laravel Macroable.
- Unsupported syntax and rules fail explicitly. Native analysis does not invoke
  PHP; trusted PHP oracle execution is separate.

The stable compatibility aliases are not a complete linting replacement. M1 and
M2 remain incomplete. General multi-rule dispatch, most rules, the fixer, complete
reports, cache/parallel execution and release packaging remain open. The inventory
contains 204 bundled sniffs; pinned PSR12 selects 60. One rule and selected files
are not whole-standard or ecosystem parity. No defensible overall completion
percentage or measured native speedup has been established.

Some older prose in `docs/roadmap.md` is stale, including statements that native
linting and native token comparisons do not exist. Use this checkpoint and the
actual implementation/evidence when reconciling it; do not infer completed gates.

## Unfinished branch work

Modified files at pause:

- `.github/workflows/ci.yml`
- `compatibility/manifest.json`
- `crates/xtask/src/main.rs`
- `crates/xtask/src/project_probes.rs`
- `crates/xtask/src/tokenizer_parity.rs`

The new `parity --suite project-token-fields` command compares complete exported
lexical/mapped projections on the four completed project inputs in both PHPCS and
PHPCBF modes. It shares the existing native projection and reference validation.
Four unsupported source files remain explicit non-passing gaps. Auxiliary state
is structurally checked but is not compared natively. No production tokenizer or
rule behavior was changed in this branch.

The initial live run reported 8 comparisons, 4 explicit gaps and 0 mismatches.
It did not reveal a native field mismatch requiring an implementation fix.

Remaining work before considering this slice complete:

1. Review the existing diff and reconcile it with the chosen product direction.
2. Finish the compact evidence baseline and ADR0085. The modified manifest already
   references `docs/adr/0085-project-token-field-comparisons.md` and
   `compatibility/baselines/php-project-token-fields.json`; neither exists yet.
3. Build the final workspace, then rerun the relevant live suites against that
   build. Do not rebuild concurrently with differential captures.
4. Reconcile roadmap/status prose; run coverage, inventory and status review/check
   gates. Do not generate an approval fingerprint for unfinished evidence.
5. Make logical commits, push and open a PR only after verification is complete.

## Verification recorded before pause

These are historical results, not checks rerun while writing this note:

- Formatting check passed.
- Workspace/all-target Clippy with warnings denied passed.
- Workspace tests passed: 365 unit/integration tests and 24 doctests.
- Rustdoc with warnings denied passed.
- Initial workspace build passed; final-build focused captures remain pending.
- Initial project-token-fields run: 8 comparisons, 4 explicit gaps, 0 mismatches.
- Full `parity --suite all` remains blocked/unimplemented, not passing.

Local ignored artifacts:

- `.artifacts/project-fields-clippy.log`
- `.artifacts/project-fields-workspace-tests.log`
- `.artifacts/project-fields-rustdoc.log`
- `.artifacts/project-token-fields-initial.log`
- `.artifacts/project-token-fields-1797803539845467310-536340/`

The four source frontiers are interpolation (`DoubleQuote`), ternary (`Question`),
`Try` and `Match`. Other grammar, metadata, annotation and rule gaps remain beyond
those first observed blockers. Source/license bytes and pinned dependencies were
not changed. No benchmark artifacts or performance claims were added.

Pins: PHPCS 4.0.4 at `bbdc3d0532623e21838b7041a4364383a8126f96`, PHP 8.5.12
oracle, Mago 1.40.0, Rust 1.96.0. Use the installed Rust toolchain, for example
`PATH="/home/kevinquillen/.cargo/bin:$PATH" cargo ...`.

## Product decision still open

The user originally expected a translation layer that could execute existing
PHP sniffs in Rust. Current Comb instead requires native implementations of the
sniffs it supports. XML can configure an implemented rule; it cannot supply the
algorithm of an arbitrary PHP sniff. Modified PHP implementations do not
transfer automatically. Unchanged custom PHP sniffs would require a compatible
runtime or an explicit PHP execution mode, neither implemented here.

A possible alternative was discussed, not approved:

- Implement rules in Rust using a shared rule API.
- Use TOML for selecting/configuring rules and a deliberately bounded set of
  declarative checks, such as forbidden calls or naming patterns.
- Focus on targeted fixes, reusable standards packages and selective PHPCS
  migration rather than full behavioral/runtime compatibility.
- Prove the model with a configurable whitespace rule, a declarative forbidden-call
  rule and a complex Rust rule before committing to many ports.

Rust plus TOML alone does not differentiate Comb from Mago. Mago already offers
configurable rules, style presets and documented extension facilities. Any renewed
project should identify a concrete user need and compare existing tools first.
Do not switch engines, upgrade Mago, add plugin runtimes or change compatibility
promises based on this discussion alone.

No mature PHP-to-Rust compiler suitable for automatically translating PHPCS was
identified. AI-assisted translation plus exact upstream tests could accelerate
native ports, but its throughput has not been measured on a representative batch.
The example discussed was Generic.WhiteSpace.ScopeIndent: 1,390 lines including
documentation, with scope-aware diagnostics and coordinated whitespace fixes.

## Estimates and next decision

The earlier overall completion percentage was speculative and was withdrawn.
Planning ranges discussed were 3-7 focused working days for a small preview with
a two-week budget, 4-8 working weeks total for PSR12 linting, another 2-4 weeks for
PSR12 fixing, and potentially months for the complete original contract. These
are unvalidated planning estimates, not delivery commitments or measured capacity.

Before resuming, choose whether to continue the original port, investigate a
bounded native standards tool, or archive the experiment. If implementation
resumes, prefer coherent rule batches and measure useful capability and actual
porting throughput rather than PR count. Preserve upstream tests and explicit
unsupported behavior throughout.
