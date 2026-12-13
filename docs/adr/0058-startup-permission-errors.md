# ADR 0058: Inaccessible configuration parents and catalog roots

Status: Accepted under the user's 2026-12-13 graceful configuration failure policy

## Observations

The user instructed Comb to fail gracefully with a helpful error when it cannot
parse configuration. ADRs 0056 and 0057 apply that policy to persistent-file and
XML read failures. Two further startup permission cases are now observed under
Linux UID/GID 1000:1000, with genuine failed metadata/directory reads.

A CodeSniffer.conf symlink whose target's parent is inaccessible makes pinned
PHPCS ignore the config: its is_file check returns false, and --version succeeds
with exit 0. Existing native Comb returns an unreadable-config error with exit 16.
The original literal target bytes and link remain unchanged.

An inaccessible installed-standard root makes the pinned DirectoryIterator throw
an uncaught UnexpectedValueException, exiting 255. The oracle uses unchanged
copied Config and Standards classes to bind this root to the disposable package.
Earlier native Comb returned exit 16 with only a pathless Permission denied error.

## Decision and implementation

Apply the approved graceful failure policy: retain the native unreadable-config
error when metadata access fails. Do not treat a config that cannot be accessed
as absent, replace its symlink or proceed using defaults. Missing config retains
its existing behavior; this does not make optional config mandatory.

For failed catalog enumeration, keep empty stdout and exit 16, identifying the
lexical root and operating-system reason. Preserve the typed root and original
io::Error in EnumerationError::DirectoryRead, including Error::source. The CLI
renders raw path bytes for both constructor and later settings errors. Do not
return a partial list, bypass permissions or imitate a PHP stack trace.

Adding DirectoryRead is a breaking public API change. Directory/entry reads
previously wrapped in EnumerationError::Io now use DirectoryRead, so exhaustive
matches and callers matching the old failure shape must update. Successful
enumeration, relative-root/resource errors, pins and dependencies do not change.

The PHP/native output and exit-status differences stay explicit in the manifest.
They follow the approved helpful-failure instruction and do not become passing
PHP comparisons merely because native regressions pass.

## Evidence and limits

Native regressions cover both commands: inaccessible config parents before
version/set, and inaccessible default/configured roots before list/version, plus XML-selected
installed roots during deferred settings.
They verify actual PermissionDenied, cause retention, empty stdout, exit 16,
unchanged directory permissions, config bytes and symlink targets. The catalog
path regression failed before implementation. Privileged environments that can
access the restricted fixtures fail explicitly; Windows ACL acceptance is open.

Independent PHP probes cover version with the inaccessible config parent and
listing with the inaccessible default root in both modes. Configured-root native
tests are not relabeled independent PHP observations. Probe calibration errors
were discarded and repeated with stable fixtures and correct catalog isolation.
Retained evidence is in
[startup-permission-errors.json](../../compatibility/baselines/startup-permission-errors.json).

These cases do not complete M1-03, platform acceptance or M1. Remaining work still
includes broader metadata/write/root failure compositions and the configuration
acceptance gate. After this slice, review M1's full remaining scope before choosing
another implementation slice.
