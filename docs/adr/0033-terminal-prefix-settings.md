# ADR 0033: Apply shared settings before terminal actions

Status: Accepted

## Context

The M1 audit found that phpcs --parallel=2 --version succeeded upstream but failed
natively. Settings already modeled parallel; the CLI terminal path recognized only
a separate selection-prefix subset. That duplication also rejected short clusters
and skipped validation of targets before informational/config actions.

## Decision

Apply each reached ordinary token through Settings before terminal or runtime
actions. Refresh the standard catalog only when a reached nonempty assignment
needs it. Preserve runtime parameter ownership and original argv indexes. Do not
restore settings again after runtime changes. Config writes occur only after all
earlier reached tokens validate.

For short help aliases, apply only the prefix within that cluster, then render
help and ignore the suffix. Unknown/unsupported earlier flags still fail first.
Render informational requests from the resulting shared presentation state. Never
capture constructor stdin or load selected XML after a terminal action. Explicit
file lists are still read and validated when reached; stdin state skips later
file-target validation but does not suppress opening a file list.

Preserve raw typed diagnostic bytes for unknown options, targets/lists, cache paths
and tokenizer failures. Tokenizer diagnostics include both explanatory lines and
Received bytes before command-specific short usage. Unsupported operations remain
explicit native errors. Bound the whole argv to 100,000 tokens/8 MiB before side
effects, as an existing native resource policy; do not claim upstream limit parity.

## Evidence

Add 25 differential transactions before implementation. The pinned oracle passes
242 observations; the initial native run fails 50, covering every new observation.
Three new native process regressions also fail initially and then pass. Final
records are linked from manifest.m1_terminal_prefixes. The historical manual audit
probe remains unchanged and is superseded by the parallel-version regression.
Native tests run without PHP on PATH and check config files remain absent after
earlier errors or help. Inert input lists are byte-checked in both fixture trees.

## Consequences

Modeled settings/targets now share validation across analysis startup and terminal
prefixes. This does not implement installed-standard listing, explain, interactive
fixing, filters, generators, bootstrap execution or PHP INI effects. Constructor
stdin/XML behavior and native analysis remain separate. Full M1 and all-suite
parity remain incomplete. No benchmark or ecosystem compatibility claim is made.
