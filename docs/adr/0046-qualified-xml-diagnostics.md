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
bindings and expanded-attribute uniqueness. The guard admits reviewed absolute opaque and hierarchical ASCII URI forms.
Opaque bodies retain their conservative character subset. Hierarchical forms
validate authority, path, query, fragment and percent escapes as described below.
Empty default namespace resets are supported. Declaration values are decoded
before binding/identity checks; URI percent escapes retain their lexical identity.

Unverified URI forms, relative or warning-bearing URIs, duplicate declarations,
reserved/unbound/empty-prefixed bindings, alias-expanded attribute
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

Complete namespace warning/error recovery, unverified URI forms and failed
namespace declaration attributes still need differential verification. Declaration/encoding
and unknown ordinary XML behavior also remain open under M1-02. This is scoped
Linux oracle evidence, not full libxml, platform, ecosystem or M1 acceptance.


## Follow-up: absolute hierarchical namespace URIs

Nineteen additional negative-only layouts extend diagnostic evidence to HTTP/HTTPS
URIs with hosts, ports, paths, queries, fragments, percent escapes, user information
and IPv6 literals. Default namespaces, local rebindings, schema-location metadata
and Unicode/BOM/CRLF source positions are covered. The initial fifteen layouts
produced 30 native output mismatches; four later controls verify compositions.

The local guard follows [RFC 3986 component boundaries](https://www.rfc-editor.org/rfc/rfc3986.html#section-3):
optional user information, a nonempty registered name or IPv6 host, and an optional
numeric port from 0 through 65535. Path, query and fragment use their distinct
ASCII character classes with complete percent-escape triples. It performs no
normalization, DNS, URI resolution, schema validation or fetching. The same URI
bytes continue to determine namespace identity after XML decoding.

Empty authorities, empty/out-of-range ports, IPvFuture, scoped IP literals,
non-ASCII IRIs and broader opaque forms still lack mapped recovery. Malformed
escapes, authorities, fragments and other warning-bearing URI syntax remain
unmapped. These are explicit diagnostic coverage gaps; parser acceptance remains
unchanged. This helper is private to diagnostic preflight and is not a general
public URL validation API or an execution selector.

[namespace-uri-diagnostics.json](../../compatibility/baselines/namespace-uri-diagnostics.json)
retains initial/final observations, source/tool/binary hashes and gate results.
Native regressions preserve exact HTTP-namespace failure output without PHP,
leave XML bytes unchanged, and keep unverified warning/URI forms unmapped.


## Follow-up: inherited namespace attribute syntax

Malformed attribute constructs under inherited bindings now have reviewed mapped
recovery, including missing values and whitespace and duplicate-before-fatal
ordering. The current tag must declare no namespaces; completed preceding
attributes must not introduce unbound/expanded-duplicate warnings. Completed current-tag declarations and incomplete bound namespace tags now have
shared lexical recovery under [ADR 0048](0048-namespace-declaration-recovery.md).
Failed declarations and unverified namespace warning paths still need coverage. [ADR 0047](0047-xml-attribute-recovery.md) also records the
native missing-separator acceptance fix and its failing baseline.
