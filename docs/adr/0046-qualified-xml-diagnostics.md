# ADR 0046: Qualified XML tag diagnostics

Status: Accepted

## Context

Bound qualified elements are supported configuration input. Malformed documents
using those elements still need PHPCS's ordered libxml messages and positions.
An opening prefixed tag is displayed by its local name. A mismatched closing
tag is displayed by its local name when the opening tag was prefixed, but keeps
its QName when the opening tag was unprefixed. Comparing namespace URIs or only
local names would miss lexical mismatches between different prefixes.

Twenty negative-only command layouts passed the pinned oracle and produced 40
native output mismatches across both modes. Three additional controls verify
Unicode attribute names, an escaped namespace URI and the explicit xml binding.

## Decision

Extend bounded diagnostic recovery to valid Unicode QNames and reviewed bound
namespace contexts. Keep the original QNames on the recovery stack for mismatch
detection, while rendering the observed local-name/QName distinction. Preserve
Unicode-scalar columns, BOM/CRLF behavior, message order, raw paths, streams,
status and unchanged configuration/XML bytes. XML acceptance remains the parser's
responsibility; this does not admit any previously rejected XML construct.

Before claiming a complete diagnostic list, check scoped namespace declarations,
bindings and expanded-attribute uniqueness. The guard admits a conservative
absolute ASCII URI subset: an alphabetic-initial scheme, followed by a nonempty
sequence of letters, digits, hyphens, periods, underscores, tildes or colons. The
built-in XML namespace URI is also admitted. Empty default namespace resets are
supported. Declaration values are decoded before binding/identity checks.

URI authority/path/query/escape syntax, relative or warning-bearing URIs, duplicate
declarations, reserved/unbound/empty-prefixed bindings, alias-expanded attribute
duplicates and malformed namespace attribute constructs remain unmapped. Those
contexts can introduce additional libxml warnings or different recovery paths;
emitting only the structural error would falsely claim exact diagnostics.
Their existing native acceptance/rejection behavior is unchanged. Extending the
guard is remaining work, not an approved permanent incompatibility.

The guard counts at most 100,000 namespace-context attributes and reuses the
bounded ancestor stack rather than cloning inherited binding maps. Diagnostic
recovery keeps the existing 100-message, 128-depth and event/input limits. It
never resolves entities, fetches schemas, invokes PHP or changes source bytes.

## Verification

Twenty-three exact malformed strings are admitted by the isolated command
oracle's preflight. They cannot reach valid XML processing or extension execution.
Appended XML and arbitrary context still fail preflight. Both modes compare full
stdout/stderr/status/config bytes. The new layouts cover roots, same/different/
missing prefixes, same-URI aliases, local declarations/rebindings, Unicode names,
duplicate attributes, entity/CDATA failures and multiple-error recovery.

Native tests independently verify selected exact messages, CRLF headers, columns,
unmapped warning/URI boundaries and no-PHP CLI execution with unchanged XML.
Compact initial/final evidence is retained in
[qualified-xml-diagnostics.json](../../compatibility/baselines/qualified-xml-diagnostics.json).

## Remaining work

Complete namespace warning/error recovery, broader URI forms and malformed
namespace attributes still need differential verification. Declaration/encoding
and unknown ordinary XML behavior also remain open under M1-02. This is scoped
Linux oracle evidence, not full libxml, platform, ecosystem or M1 acceptance.
