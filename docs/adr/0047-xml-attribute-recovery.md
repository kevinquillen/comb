# ADR 0047: XML attribute separators and inherited namespace recovery

Status: Accepted

## Context

The XML token reader can expose adjacent quoted attributes without enforcing the
required whitespace between them. Native parsing accepted three reviewed layouts
that pinned SimpleXML rejects, including attributes inside inert metadata.
Separately, malformed attributes inside inherited namespace scopes lacked mapped
diagnostics, and duplicate attributes before a fatal construct lost part of the
ordered libxml cascade.

Three model layouts passed the oracle and produced six native validity mismatches.
Twenty-two negative CLI layouts passed the oracle and produced 42 output
mismatches in both modes; one layout already matched before implementation.

## Decision

Require XML whitespace before every attribute in the native source-range pass.
This supplements token/attribute syntax validation and applies equally to ordinary
settings and inert metadata. Adjacent attributes now produce a typed Malformed
failure instead of a successful document.

Extend diagnostic preflight for malformed attributes when the current tag has no
namespace declarations. The element and completed attributes before the failed
construct must use verified inherited or built-in bindings. Earlier unbound or
alias-expanded duplicate attributes keep recovery unmapped because they can add
namespace warnings. Current-tag declarations, incomplete namespace start tags
and unverified warning paths remain separate gaps.

Preserve the pinned missing-value attribute local name and missing-separator
construct failure. A fatal attribute construct emits earlier duplicate errors
after the construct error and before the unfinished-start-tag detail. Failed
current attributes do not acquire a duplicate entry. Numeric-zero and undefined
entity cases verify those stopping points. Recovery never repairs the XML,
executes a directive, resolves an entity or changes source bytes.

## Verification

The structural model corpus compares rejection for three missing-separator
layouts. Full CLI observations cover plain/qualified attributes, missing values,
assignments and whitespace, duplicates before unquoted/zero values, undefined
entities, EOF stopping points, inherited HTTP namespaces and Unicode/CRLF names.
Only exact negative strings are admitted by oracle preflight; appended or
arbitrary XML remains excluded.

Native regressions verify malformed classification, exact duplicate/cascade order,
unmapped namespace-warning boundaries and complete no-PHP CLI output with
unchanged XML bytes. Compact initial/final observations and provenance are in
[xml-attribute-recovery.json](../../compatibility/baselines/xml-attribute-recovery.json).

Existing input/depth/node/attribute/message bounds stay in force. No dependency,
upstream pin, external entity policy or executable-extension boundary changes.
Current-tag namespace declarations with malformed attributes, incomplete namespace
tags and full namespace warning recovery remain open under M1-02. Linux oracle
evidence does not establish full libxml, platform, ecosystem or M1 acceptance.
