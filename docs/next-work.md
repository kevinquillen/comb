# Next work

Queue reviewed on 2026-12-12 after PR #51. Each item advances the M1 exit checklist
and carries its applicable differential verification. A work item can span several PRs.

1. Verify persisted constructor defaults. PR #52 verified isolated empty, zero
   and nonempty values for all fourteen settings read by restoreDefaults, adding
   84 matching observations in both command modes.
2. Verify CLI overrides and protected-value precedence, including cross-setting
   interactions and later XML batches. The current slice verifies a fourteen-setting
   matrix across CLI, late Config calls and actual XML arguments, adding 84
   matching observations. Conditional error paths remain open.
3. Complete constructor discovery and input-order coverage. Twelve ordinary
   file-list/stdin/project-discovery compositions now match in both modes. Live
   terminal and platform-specific behavior remains under item 8.
4. Resolve XML namespace and qualified-name gaps. Unicode prefixes and qualified
   attribute names now match the pinned parser on the reviewed range/scope corpus. Qualified
   directive handling and namespace diagnostics remain open.
5. Complete declaration, encoding and malformed-XML diagnostics.
6. Match filesystem startup failures and configuration error aggregation.
7. Verify the development standard catalog and bundled XML layout.
8. Verify stdin, terminal, path and environment behavior across platforms.
9. Run the complete M1 acceptance matrix and reconcile remaining decisions.
10. Begin M2 with the tokenizer oracle and lossless token comparisons after M1
    acceptance closes.

The selected broad checkpoint remains recorded in generated project status. The current
focused evidence records 1,040 argument-settings comparisons with zero mismatches.
XML namespace and qualified-name support is the next active task.

See [the default-case index](../compatibility/constructor-defaults.json),
[focused evidence](../compatibility/baselines/constructor-defaults.json) and
[the exit checklist](m1-exit-checklist.md).
