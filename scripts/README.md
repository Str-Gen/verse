# Developing Verse

See the [build and installation guide](../README.md) and [live desktop handoff](../HANDOFF.md).

## Checks

Run from the root of the workspace.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
./scripts/test.sh unit
./scripts/test.sh native
cargo build --locked -p reader-cli
python3 scripts/check_recovery.py
```

The unit suite runs Rust workspace tests and Python tests for process measurement and vocabulary. The native suite runs the Verse tests with Rune tooling enabled. Both suites disable ranking credentials. Headless checks leave live compositor, file picker, screen reader and GPU testing to a desktop session.

The recovery check uses synthetic editions under `scripts/fixtures` to verify that proposing a new location leaves saved state intact. It writes its report to ignored `scripts/evidence`. Keep private books, profiles, screenshots and measurements out of Git.

Use `scripts/export.sh --help` for the diagnostic importer. The experimental `python3 scripts/mobile.py android` and `python3 scripts/mobile.py ios` packaging helpers use the Rune revision in Cargo.lock. They require the corresponding platform tools.

## Profiling

The shared reader has a repeatable profiling workload for normalized JSON exports:

```sh
CARGO_PROFILE_RELEASE_DEBUG=1 CARGO_PROFILE_RELEASE_STRIP=false cargo build --release --locked -p reader-core --example profile_reader
mkdir -p docs/private
perf record -g -o docs/private/reader.perf -- target/release/examples/profile_reader book.json window 300
```

The `open`, `window`, and `piece` workloads accept an iteration count. Window and piece reads visit deterministic distant positions. Output separates initial book opening from the timed loop; process-level counters include both. Keep the same input, compiler settings, and workload for before/after comparisons. Measure native rendering in a running Verse window separately.
