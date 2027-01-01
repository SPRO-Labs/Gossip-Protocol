# Production reference implementation: Rust

This is a portable library design, not a deployment or network architecture. The Python reference oracle defines testable draft behavior; Rust should implement the same specification rather than invent another dialect.

The workspace contains `gp-core` with the canonical model and registry validation and `gp-syntax` with `parse_a(&str)` and `encode_a(&[Record])`. Errors report a protocol code and, where available, a zero-based UTF-8 byte offset. Run `cargo test --workspace --locked` to check the shared GP-A fixtures, parser limits and generated cases against Python. Set `GP_PYTHON` to select the interpreter. The differential suite also mutates fictional bodies with a fixed seed and verifies accepted records round-trip canonically. Run `cargo bench -p gp-syntax --bench gp_a --locked` to measure warm p50 and p95 parser and encoder latency. The harness samples independent operations after warmup, including result destruction. A separate untimed sample counts successful allocation and reallocation requests and the requested bytes. These totals include repeated allocations and reallocation sizes. The first parse includes registry initialization and reports one sample per process. The latency path uses the counting allocator with counters disabled. CI runs the GP-A, GP-X and envelope libFuzzer round-trip target from the public fictional seeds. See the [conformance report](../conformance/REPORT.md) for reproduction commands.

GP-X, envelopes, human rendering and the CLI currently share the `gp-syntax` crate. See the [CLI and SDK guide](RUST-SDK.md) for the supported interfaces. Candidate workspace boundaries:
- gp-core: typed record/value, registry, error codes, limits, semantic validation.
- gp-syntax: bounded lexer/parser and deterministic A encoder, streaming input where safe.
- gp-context: immutable dictionary validation, canonical serialization, SHA-256, alias resolution/encoding.
- gp-envelope: strict JSON envelope decoder, mode and context negotiation contracts; no network required.
- gp-human: exhaustive human renderer; optional model-driven translation behind an explicit interface, never trusted without validation.
- gp-cli: parse, render, normalize, validate, inspect dictionary, compare; exit codes and machine diagnostics.
- gp-bench: tokenizer adapters and reproducible corpus runners.

Use serde with explicit key-duplicate checks, exact decimal lexical representation rather than floats, UTF-8-safe offsets, tested hash implementation, bounded recursion. Consider handwritten lexer or vetted parser library; select via benchmark. No async runtime or database required by core. Provide no_std evaluation only if useful; do not sacrifice correctness. Publish language bindings after core conformance.

Performance: benchmark cold/warm parser & encoder throughput, allocated bytes, p50/p95 latency, alias break-even, and large malformed inputs; avoid untrusted allocations. Validate semantics even on a cached parse. No benchmark numbers until measured.

Interfaces: parse_a(body)->Records; parse_x(body, verified_dictionary)->Records; encode_a(records)->Text; encode_x(records, dictionary)->Text; render_h(records)->Text; validate_envelope(envelope)->Records; compare(records, records)->bool.

A public CI matrix should run unit tests, conformance, property-based round trips, Unicode cases, fuzz targets, formatting, clippy, and security dependency checks. Rust/Python differential tests must pass identical corpus. Publish a conformance report for each release.
