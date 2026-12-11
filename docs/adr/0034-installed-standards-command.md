# ADR 0034: Installed-standard metadata display

Status: Accepted

## Context

Pinned PHPCS/PHPCBF short flag -i prints installed standards and exits successfully
before constructor stdin, XML loading or analysis. Catalog traversal and natural
ordering were already modeled; the native command still rejected this action.
Displaying filesystem markers must not imply that native sniffs are available.

## Decision

Treat -i as an immediate short-cluster terminal action alongside help aliases.
Apply preceding modeled flags/targets first, then enumerate the current runtime
catalog. Earlier errors win and suffix flags/config writes are ignored. Use the
existing ordered catalog helper without a global re-sort. Preserve raw name bytes,
zero/one/many wording, separators and platform line endings. Do not colorize names,
read marker XML or invoke PHP. Failed enumeration returns an error without a partial
listing. Existing catalog resource bounds remain in force.

Query actual package/configured roots, including runtime first-value protection.
Do not invent a bundled standard list. An empty development installation returns
the upstream empty-catalog message with exit 0. Native rule availability and runtime
XML distribution remain separate work.

## Evidence

Add 20 reviewed transactions before implementation. The pinned oracle passes 282
observations; initial native comparison fails 34. Existing help/earlier-error cases
already pass. Two new process tests fail initially, then pass without PHP on PATH.
A private formatter test preserves invalid UTF-8 bytes and supplied root order.

For installed_catalog cases, the oracle uses unchanged pinned Config.php and
Standards.php copies in equivalent disposable installations. Standards' original
dirname-based package root now points at generated inert markers just as on the
native side. No override or simulated enumerator replaces upstream logic. Source
copies/markers are byte-checked and the Standards source hash is retained. Legacy
cases retain their previous observer boundary. Compact records are linked from
manifest.m1_installed_standards_command.

## Consequences

Native command entry points can display metadata in both modes, including within
short clusters. Pure parsing helpers without filesystem context remain separate.
Listing does not prove native standard/sniff support. Live macOS/Windows PHP and
inaccessible/non-regular filesystem error behavior remain outside this Linux oracle
evidence. M1/full parity remain incomplete; no speedup or ecosystem claim is made.
