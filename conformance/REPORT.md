# Experimental GP v0.1 conformance

The Rust GP-A parser and encoder and the Python reference run the shared GP-A fixtures and cross-domain examples. They compare acceptance, canonical records and output spelling on 180 generated cases and 2,048 deterministic mutations. The generated cases also check protocol error codes. Mutation cases with multiple faults compare rejection regardless of diagnostic order.

Run the conformance and benchmark commands from the repository root.

```sh
python3 -m unittest discover -s tests
python3 -m packs.validate
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo bench -p gp-syntax --bench gp_a --locked
```

For the GP-A fuzz target, install a nightly Rust toolchain and cargo-fuzz 0.13.2. Use a temporary corpus so generated cases stay outside the source tree.

```sh
rustup toolchain install nightly --profile minimal
cargo +nightly install cargo-fuzz --version 0.13.2 --locked
corpus="$(mktemp -d)"
cp fuzz/seeds/* "$corpus/"
cargo +nightly fuzz run gp_a "$corpus" -- -seed=231 -runs=10000 -max_len=65537
```

The Rust suite also runs the shared GP-X and timestamp fixtures, a pinned dictionary digest vector, mismatch and fallback tests, and CLI tests for human rendering and atomic errors. The fuzz target exercises A/X round trips and envelope validation. The benchmark measures the executing machine. Token efficiency and human comprehension require separate measurements.

## Local dictionary overhead

One aarch64 macOS run with Rust 1.90.0 used the fictional two-entry dictionary and the single-record dependency in the benchmark harness. Each operation had 200 warmups and 2,000 timed samples. Dictionary initialization measures per-session setup with an already-running process. Verify and parse uses an initialized dictionary.

| Operation | p50 ns | p95 ns | Allocation requests | Requested bytes |
|---|---:|---:|---:|---:|
| Initialize dictionary | 2,541 | 2,791 | 39 | 5,334 |
| Verify and parse GP-X | 292 | 333 | 7 | 557 |
| Encode GP-X | 125 | 167 | 3 | 56 |
