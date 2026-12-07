# 0001: Pin the oracle before implementing native behavior

Status: accepted for the initial development slice.

Comb uses PHPCS 4.0.4 at `bbdc3d0532623e21838b7041a4364383a8126f96`
as its first behavioral oracle. This is a stable 4.x release. Its original
BSD-3-Clause notice is preserved in `compatibility/oracle/PHPCS-LICENSE.txt`.
The project has no affiliation with PHPCSStandards.

The host has no PHP installation. The primary oracle runs PHP 8.5.12 and
Composer 2.11.2 from a digest-pinned Composer image. The Dockerfile adds `pcntl`
to exercise parallel execution. Exact PHP version, loaded extensions, upstream
SHA, dependency lock hash, license hash, and Dockerfile hash are verified before
oracle tests or inventory export.

The base image is pinned by digest. Building `pcntl` uses the image's package
repositories, so the resulting container is not claimed bit-reproducible across
rebuilds. Each benchmark records the actual derived image ID. A fully immutable
redistributable oracle image is deferred; it would require a separate approved
publishing workflow.

Upstream's `composer.json` disables lockfile creation. A separate development-only
manifest preserves its PHPUnit constraint and records a Composer lockfile.
Dependencies install into the ignored upstream vendor directory. Upstream
tracked files and fixtures remain unchanged. No Composer plugin or install
script is needed.

Tests copy the checkout into disposable containers without preserving host
ownership, so Git-dependent tests work without weakening Git's ownership checks.
The real repository is read-only. No test mutates its index. Network access is
disabled during oracle execution.

Inventory uses reflection on the pinned source. It includes every bundled sniff
class, source declaration and method, report, generator, tokenizer, filter,
ruleset reference, and documented CLI option. Abstract declarations are counted.
Diagnostic suffixes, dynamic messages, and a fully resolved dependency graph
remain explicit inventory gaps. All native features start as unstarted.

The Rust harness uses byte comparisons and records process status, stdout,
stderr, monotonic duration, and fixed-file bytes. Its self-tests inject changed
diagnostics, exit codes, and fixed bytes and require those changes to fail.
It is not yet a complete native-versus-oracle case runner.

The first benchmark corpus is the pinned upstream's production PHP source.
Three warmups precede at least 15 measured runs, with application caching
disabled. Quiet JSON output avoids variable upstream timing text on stderr.
No source bytes or diagnostics are normalized. CPU and process-tree RSS are
reported unavailable. Framework corpora, paired release-build comparisons,
PHPCBF benchmarks, hooks, and latency budgets remain pending.

Rust dependencies are limited to Serde/serde_json for structured artifacts,
SHA-256 for pin verification, and tempfile for isolated tests. Their locked
license metadata and the Composer dependency licenses are recorded in
`compatibility/oracle/dependency-licenses.json`. No lexer/parser is selected,
and no Mago code is reused. Rust license metadata was read from cached crate
archives after verifying their SHA-256 checksums against Cargo.lock, including
packages for targets that were not built locally. Distribution notices remain
separate release work.
