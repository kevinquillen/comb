# Next work

Queue reviewed on 2026-12-13 UTC after PR #71. Each item advances the M1 exit checklist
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
   attribute names match the reviewed range/scope corpus. Bound qualified roots
   and inert prefixed child subtrees now have matching model/planning coverage.
   Reviewed bound-namespace CLI tag/attribute diagnostics now match, including
   common absolute HTTP/HTTPS URI forms. Unverified URI forms, warning/error
   recovery and failed namespace declaration attributes remain open. Expanded-name alias warnings now render alongside
   verified fatal errors within one document. Eight local include layouts verify
   successful-document warning isolation without a native state change. Completed
   declarations before later failures and incomplete bound namespace tags now
   have reviewed CLI coverage, alongside separator rejection. Twenty relative
   URI layouts verify default warnings, quiet prefixed bindings and ordered
   lexical/tag/EOF compositions. Failed declarations/bindings and invalid or
   unreviewed URI diagnostics remain open.
5. Complete declaration, encoding and malformed-XML diagnostics.
6. Match filesystem startup failures and configuration error aggregation. Ordered
   missing-reference caches now retain duplicates and nested/exclusion/root order,
   with fatal XML and reached file-input priority. Cached rule-setting errors
   now compose across the four reviewed pre-registration classes. Missing/non-file
   standard validation has twelve additional matching layouts. The user-approved
   graceful failure policy retains explicit unreadable persistent-config errors;
   malformed literal config now identifies its path. PR #70 adds typed path/cause
   errors identify selected/included XML reads, with explicit PHP-output differences.
   Eleven symlink startup layouts now match, preserving canonical paths and order.
   Inaccessible config parents and default/configured/XML catalog roots have real
   denied-access regressions under the approved graceful-failure policy. Broader
   metadata/root/write compositions and platform acceptance remain open.
7. Development catalog/layout acceptance is complete for the default Cargo
   layout. Seven retained rulesets, actual third-party/default/project resolution,
   debug/release listings and unchanged bytes have native/oracle evidence. Broader
   startup/platform failures and sniff execution retain their separate owners.
8. Verify stdin, terminal, path and environment behavior across platforms.
9. Run the complete M1 acceptance matrix and reconcile remaining decisions.
10. Begin M2 with the tokenizer oracle and lossless token comparisons after M1
    acceptance closes.

The selected broad checkpoint and counts are recorded in [generated project
status](status.md). After the current permission slice, pause implementation for a whole-M1 scope
review: list concrete remaining exit work and blockers, separating coverage
additions from closed requirements. Namespace and other M1 gaps remain open. This queue
does not replace the full M1 acceptance checklist.

See [the default-case index](../compatibility/constructor-defaults.json),
[focused evidence](../compatibility/baselines/constructor-defaults.json) and
[the exit checklist](m1-exit-checklist.md).
