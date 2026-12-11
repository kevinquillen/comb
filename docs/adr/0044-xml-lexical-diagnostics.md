# ADR 0044: XML lexical and attribute diagnostics

Status: Accepted

## Context

Pinned Ruleset::processRuleset retains libxml's ordered errors, including cascades
from a single attribute construct. Matching only a first parser error misses
messages, stopping points and subsequent recovery positions. Initial probes of
37 layouts produced 74 native mismatches; seven mixed-error layouts expanded the
pre-fix baseline to 88 mismatches. Two further CDATA boundaries verify recovery.

## Decision

Extend the existing bounded diagnostic recovery, while keeping the native XML
adapter responsible for acceptance. Recover verified duplicate/missing/unquoted/
unclosed attribute values, literal less-than bytes, predefined/undefined and
numeric entity references, truncated tags, unfinished comments/CDATA, invalid
CDATA terminators and supported XML declaration ordering. Preserve message order,
raw paths, line/column, exit 16, streams and short usage.

Fatal attribute errors retain the observed construct and unfinished-start-tag
cascade. A numeric zero terminates attribute recovery but not text recovery.
Undefined/invalid references never invoke an entity resolver. A lexical reader
can resume after an unfinished reference while retaining the tag stack. Recovery
stops without a mapped list for unverified syntax or when existing bounds are
exceeded; the original typed native error remains available.

Supported UTF-8/XML 1.0 declarations can precede tag diagnostics. Reserved xml
processing-instruction targets that are malformed declarations now classify as
malformed rather than unsupported; they remain rejected and never execute.
Other processing instructions, DTDs, namespace contexts, alternate encodings and
versions keep their explicit unsupported boundaries.

CDATA recovery preserves pinned libxml previews, including its short-input
Unregistered error message. After illegal ]]> in content, libxml consumes three
bytes but charges two columns; repeated sequences retain that bias until LF
resets the column. Mixed-error, repeated and newline oracle probes verify this
behavior. Header EOL stays caller-selected and detail separators remain raw LF.

## Verification

Forty-six layouts extend the isolated command corpus. They include Unicode/BOM,
multiline positions, duplicate and repeated attributes, quote forms, numeric
control/surrogate/out-of-range references, declaration failures, CDATA preview
lengths and mixed lexical/tag errors. Actual unchanged PHPCS and PHPCBF compare
complete output/status/config bytes. Negative oracle admission remains an exact
reviewed non-executable corpus plus the prior tag-free inputs. Arbitrary or
appended XML still fails preflight, and input/source bytes remain checked.

Native regressions cover exact cascades, declarations, CDATA details, resource
bounds and 512 deterministic byte payloads across attribute/text contexts. The
initial regression failed before implementation. Old assertions that newly mapped
errors had no mapping are replaced by exact mapped expectations; namespace,
encoding/version, numeric-syntax and other unsupported boundaries remain tested.
No upstream fixture, pin, dependency or executable-extension policy changes.

## Remaining boundary

This closes the reviewed lexical/attribute cases, not full libxml parity or M1.
Namespace diagnostics, alternate XML versions/encodings, unverified declaration
and numeric-reference grammar, non-ASCII entity names and a CDATA preview that
would split a UTF-8 scalar remain unmapped. Filesystem/startup failure diagnostics
and full environment/platform acceptance also remain open. Oracle evidence is
Linux on PHP 8.5.12/libxml 2.13.9; native platform tests do not establish live PHP
equivalence on Windows/macOS. No PHP/libxml dependency, fallback or resolver is added.
