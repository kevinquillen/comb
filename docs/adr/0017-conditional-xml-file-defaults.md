# 0017: Defer XML file defaults until Config batch application

Status: accepted for a bounded M1 library slice. Native analysis remains disabled.

ArgumentBatch now carries file_defaults separately from ordinary selected argv.
The plan retains every file directive's decoded text and origin, including empty
text and mode flags. File mode predicates are deliberately not applied: pinned
processRuleset does not call shouldProcessElement for file directives.

settings::apply_plan applies initial CLI tokens, then visits the recorded batches.
Before each batch, it checks whether effective files are empty. If so, it appends
all file defaults after ordinary arguments and applies one Config call. The check
precedes that call's file-list/stdin/flag effects. If no tokens remain, there is no
Config call. Default text is neither trimmed nor assumed to be a pathname; dash
requests stdin and supported option text goes through the ordinary argv parser.

This preserves nested precedence without giving the raw planner an artificial
Config state. An included or excluded document can populate files before its
parent. The first sibling with targets suppresses later sibling defaults. Empty
or flag-only defaults can leave later defaults eligible. CLI files suppress XML
defaults but do not suppress ordinary XML arguments, including file-list options.
Stdin alone does not make the files array nonempty.

The raw planner rejects known unimplemented operations in file text before rule
expansion, including executable, traversal-changing and early-exit options. This
is conservative even when CLI files could suppress that default: raw planning has
no initial CLI state. Passive unknown long options can be deferred, and error only
if selected. Strict XML resolvers still reject file directives. No PHP, source
analysis or unknown extension code is run, and no dependency is added.

The public Rust ArgumentBatch struct gains file_defaults; existing struct literals
must initialize it. Its description is now a deferred Config-call recipe, rather
than a fully selected argv list. Consumers should use settings::apply_plan for
conditional realization. Original document order, text and origins remain intact;
the shared settings token/byte/target limits apply to selected calls.

The settings oracle calls real processRuleset and Config with controlled CLI
inputs. Preflight now admits reviewed leaf file text and local XML exclusions,
checking every document before processing. The capture-only ruleset-plan probe
keeps its existing scope because it does not apply Config values. Conditional
file behavior is tested in argument-settings instead of pretending a capture-only
Config can make real file-default decisions.

Two initial native tests failed. All 272 expanded oracle observations passed;
the scaffold mismatched 48/272 and the implementation matched 272/272. Twenty-four
compact cases cover CLI suppression, same-call file lists, child/sibling/exclusion
ordering, mode behavior, text decoding, stdin and passive validation failures.
Native tests also cover origins and unsupported operations. Evidence and hashes
are retained in compatibility/baselines/argument-settings.json.

Next: remaining CLI/standard selection and stdin-content integration, persistent
configuration and full diagnostics. Pattern execution, tokenization and native
analysis remain pending. M1 is incomplete; no performance claim is made.
