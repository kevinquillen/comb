# 0019: Enumerate installed filesystem standard names

Status: accepted for an M1 library slice. Native analysis remains disabled.

`standards::installed_names` accepts ordered absolute roots and the upstream
include-Generic flag. A root containing a file named ruleset.xml contributes its
lexical basename immediately, without visiting children. Otherwise immediate
subdirectories containing that marker contribute names sorted naturally within
that root. Exact duplicates keep their first position across roots; case variants
are distinct. Marker symlinks and directory symlinks qualify. Missing/non-directory
roots and broken links contribute nothing. XML contents are never parsed.

The exact name Generic is excluded only when scanning children with the flag off.
A direct root named Generic contributes even with the flag off. Hidden standard
names qualify. Enumeration returns names, not display names, namespaces, paths or
executable classes. Existing installed_paths preprocessing and whole-standard
lookup remain separate operations. Config standard selection can now receive a
catalog derived from the filesystem instead of a supplied list.

Natural ordering translates PHP 8.5.12's case-sensitive C-locale strnatcmp
algorithm. It compares digit runs without integer conversion, distinguishes
initial leading zeros from prefixed numeric runs and preserves iteration order
for equal comparisons. This is an altered Rust translation of Martin Pool's
permissively licensed implementation, modified for PHP by Andrei Zmievski. The
complete notice, source URL and content hash are retained in third-party notices
and the manifest. No registry dependency or upstream PHPCS pin changes.

Relative roots are rejected before lookup, so callers explicitly resolve their
working-directory context. Enumeration errors propagate without partial catalogs.
The total roots plus scanned entries are bounded to 100,000; encoded root paths
plus scanned entry names are bounded to 8 MiB. These are explicit resource limits
rather than upstream allocation behavior. Raw Unix names remain OS strings;
unrepresentable direct-root basenames fail explicitly on other platforms.

The discovery suite retains its 40 prior observations and adds 21 catalog layouts.
All 61 oracle cases passed first; the native stub mismatched 21, then implementation
matched all 61. Both sides enumerate the same disposable tree, with malformed XML
markers proving selection does not read them. Native tests additionally cover
resource/context errors, lexical symlink/dot names and natural-comparison boundaries.
The evidence is Linux, C locale, PHPCS mode and closed stdin. Live platform PHP,
inaccessible directories, filesystem races and non-C locales remain unverified.

Next: compose remaining CLI/configuration and stdin-content behavior. Persistent
configuration, complete CLI diagnostics and native analysis remain pending. M1 is
incomplete, and no benchmark or speed claim is made.
