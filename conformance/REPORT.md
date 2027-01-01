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

The Rust coverage here is GP-A body conformance. GP-X, envelope validation and human rendering are currently exercised by the Python reference. The benchmark measures the implementation on the executing machine and makes no cross-machine or token-savings claim.
