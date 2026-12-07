# 0003: Verify ruleset selection before XML interpretation

Status: accepted for the second M1 implementation slice.

The native CLI still supports only informational requests. Configuration work
starts with a separate selection boundary in `comb_config::discovery`. It takes
already processed default and explicit standards. The CLI adapter must still
implement upstream splitting, normalization, repeated options, and empty-option
semantics before using this boundary for real analysis.

Explicit standards suppress project discovery, even if they equal the defaults.
Otherwise search the physical working directory and then readable ancestors.
Within each directory prefer `.phpcs.xml`, `phpcs.xml`, `.phpcs.xml.dist`, and
`phpcs.xml.dist`, in that order. A nearer directory outranks any filename in a
more distant directory. When no file is selected, retain the ordered defaults.
Selection follows file symlinks but retains their path spelling. It does not
parse XML, validate standards, read persistent PHP config, or execute bootstrap
code. Empty and malformed files must reach the later XML adapter as selected
files, rather than being silently skipped. TOML discovery is deferred to M10.

The dedicated `config-discovery` parity suite compares the library result with
upstream Config's selected standards. Its PHP adapter sets temporary default
data without writing CodeSniffer.conf, then constructs Config for each case.
Project paths are observed as fixture-relative identities. This is a structural
API observation, not a raw CLI-output parity claim. Oracle stdout/stderr, status,
suite bytes, pin data, adapter and xtask hashes remain available as evidence.
The oracle sees the disposable fixtures read-only; native selection is checked
for changed files, directories, and symlink text without traversing links.

All 22 cases passed oracle-only validation. A fail-closed native stub then
produced 22 mismatches. The implementation subsequently passed all 22 cases.
Unit tests cover invalid starts, malformed source bytes, explicit selection
without filesystem access, and Unix paths/values containing invalid UTF-8.
The filesystem checks reproduce the tested local Linux behavior. Permission
boundaries under an unprivileged user, network filesystems, and actual macOS or
Windows PHP behavior require further evidence before broader claims.

The ordered XML/rule/include/property model and XML adapter remain future M1
work. New native rules will eventually use a documented Rust sniff interface;
the public extension and registration API has not been designed. Arbitrary PHP
sniffs require a separately selected compatibility mode, also unimplemented.
No executable PHP extension support follows from this selection boundary.
