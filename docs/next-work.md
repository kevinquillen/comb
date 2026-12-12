# Next work

Queue reviewed on 2026-12-12 after PR #51. Each item advances the M1 exit checklist
and carries its applicable differential verification. A work item can span several PRs.

1. Verify persisted constructor defaults. This slice verifies isolated empty, zero
   and nonempty values for all fourteen settings read by restoreDefaults, adding
   84 matching observations in both command modes.
2. Verify CLI overrides and protected-value precedence, including cross-setting
   interactions and later XML batches.
3. Complete constructor discovery and input-order coverage.
4. Resolve XML namespace and qualified-name gaps.
5. Complete declaration, encoding and malformed-XML diagnostics.
6. Match filesystem startup failures and configuration error aggregation.
7. Verify the development standard catalog and bundled XML layout.
8. Verify stdin, terminal, path and environment behavior across platforms.
9. Run the complete M1 acceptance matrix and reconcile remaining decisions.
10. Begin M2 with the tokenizer oracle and lossless token comparisons after M1
    acceptance closes.

The selected broad checkpoint remains recorded in generated project status. This
slice's focused evidence records 956 argument-settings comparisons with zero
mismatches. CLI overrides and protection interactions are the next active task.

See [the default-case index](../compatibility/constructor-defaults.json),
[focused evidence](../compatibility/baselines/constructor-defaults.json) and
[the exit checklist](m1-exit-checklist.md).
