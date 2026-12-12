# ADR 0049: Expanded-name attribute warnings in malformed XML

Status: Accepted

## Context

Libxml can parse attributes with different prefixes but the same namespace URI
and local name while retaining a nonfatal namespace diagnostic. When the same
document also has a fatal syntax error, PHPCS renders that warning in its ordered
error list. The native guard previously left the entire list unmapped.

Twenty-two negative command layouts passed the oracle and exposed 40 native
output mismatches. Two distinct-URI controls already matched. Three warning-only
model layouts also matched before implementation, so this slice changes mapped
diagnostics without changing native XML acceptance.

## Decision

Track whether each recovered diagnostic contributes to a fatal XML failure.
Only expose an upstream invalid-XML list when a verified fatal diagnostic exists;
nonfatal warnings alone never make a document invalid. Premature-EOF detection
must still run when preceding diagnostics are warnings only.

Defer raw/expanded duplicate resolution until completed attribute records and
namespace bindings are available. Emit those issues after lexical construct
errors and before unfinished-tag detail. URI identity uses XML-decoded bytes
without URI normalization or percent decoding. Unqualified attributes retain
their separate no-namespace identity.

The duplicate checks follow the oracle's reported libxml2 2.13.9 behavior, reviewed
against [xmlParseStartTag2 in the matching source tag](https://github.com/GNOME/libxml2/blob/v2.13.9/parser.c).
An initial pass compares each expanded name with its first prefix and counts
raw-name versus alias errors. A second QName pass runs only after multiple alias
errors without an initial raw duplicate. That conditional pass explains the
additional raw-name error after repeated aliases and its suppression when another
raw duplicate was already reported. Preserve the condition and ordering.

The Rust duplicate-checking translation is altered to use safe ordered
collections. Its MIT notice is retained in
[LIBXML2-LICENSE.txt](../../compatibility/oracle/LIBXML2-LICENSE.txt), with source
and notice digests in the [license inventory](../../compatibility/oracle/dependency-licenses.json).
No libxml runtime is linked or invoked. PHPCS/PHP/image pins remain unchanged.

## Verification

The final 26 negative layouts cover alias/raw ordering, repeated prefixes,
conditional QName rescanning, URI rebinding/escaping, Unicode/CRLF, HTTP URI
identity, malformed attributes, entities, CDATA, tag mismatches and EOF. An
intermediate run found a two-mode repeated-alias mismatch; four later controls
verify the exact second-pass conditions. An auxiliary 39-sequence probe supports
the source review but is not counted as a differential suite result.

Three warning-only model layouts preserve acceptance and ordinary PHPCS views.
A private recovery regression requires an empty invalid-XML projection for a
valid warning-only document. Native process tests verify exact mixed messages
without PHP and keep XML bytes unchanged. Exact negative-only oracle preflight
continues to reject appended or unreviewed XML/context.

Compact initial/intermediate/final observations and provenance are retained in
[expanded-attribute-warnings.json](../../compatibility/baselines/expanded-attribute-warnings.json).
Existing resource limits apply to the complete warning/fatal list.

## Remaining work

Unbound/reserved/empty bindings, failed declarations, namespace URI warnings and
unverified URI forms still need recovery/acceptance work. The reviewed local include warning-buffer isolation matrix is verified in
[ADR 0050](0050-xml-warning-isolation.md).
This is scoped single-document Linux oracle evidence, not complete libxml,
platform, ecosystem or M1 acceptance.
