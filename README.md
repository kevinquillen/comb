# Comb

Comb is a behavioral Rust port of PHPCS and PHPCBF. Development is in Phase Zero.
The repository currently contains development tooling, an upstream inventory,
and oracle baselines. A native analyzer and fixer are not implemented.

Existing XML rulesets and upstream CLI behavior are the compatibility contract.
Optional TOML configuration follows core parity. No compatibility or speedup is
claimed by this initial workspace.

## Development

Rust 1.96.0 is pinned in `rust-toolchain.toml` and CI. Use rustup so the pinned
toolchain is selected. Oracle tooling currently requires Linux, Docker, Git,
and curl. Rust unit tests do not require PHP or Docker.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
```

The primary oracle is PHPCS 4.0.4 at
`bbdc3d0532623e21838b7041a4364383a8126f96`, running PHP 8.5.12.

```sh
cargo xtask upstream setup
cargo xtask upstream verify
cargo xtask upstream test
cargo xtask upstream capture
cargo xtask inventory --check
cargo xtask coverage --check
```

Setup downloads the pinned upstream release and Bashunit, builds the oracle
container, and installs locked PHPUnit dependencies with Composer plugins and
scripts disabled. It does not install host PHP or change system configuration.
The ignored `.upstream/` directory holds local source, dependencies, and tools.
The lockfile, upstream license, inventory, and raw results remain tracked.

Upstream tests run in disposable container copies with networking disabled and
the real repository mounted read-only. Git-dependent tests only modify those
copies. Upstream skips and PHPUnit deprecations are retained in the captures.
Do not treat upstream suite success as native parity.

`cargo xtask inventory` creates the initial manifest and refuses to overwrite an
existing one. Use `--check` thereafter. `cargo xtask coverage` regenerates the
coverage table from explicit feature statuses. Native implementation paths and
differential test IDs must accompany any future passing status.

```sh
cargo xtask bench --oracle --corpus phpcs-source --workers 1 --runs 15
```

This captures an upstream-only baseline with three warmups, monotonic timing,
identical quiet JSON reports, per-file hashes, raw samples, and provenance.
Docker startup is outside the per-sample timing. Results are informational
workstation measurements. Native comparisons and framework corpora are pending.

Parity suites and packaging commands currently exit with explicit blockers.
No release or publishing pipeline exists.

See [the compatibility coverage](compatibility/COVERAGE.md),
[baseline notes](compatibility/baselines/README.md), and
[the oracle decision](docs/adr/0001-pinned-oracle.md).
