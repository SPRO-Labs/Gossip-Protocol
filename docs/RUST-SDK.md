# Rust CLI and integration contract

Build from a source checkout with `cargo build --locked -p gp-syntax --bin gp`. All commands read a UTF-8 file or standard input (`-`). The dictionary argument, when used, is a separate local file. There are no network or model dependencies.

| Command | Input | Output |
|---|---|---|
| `gp parse FILE` | GP-A body | Canonical records as JSON |
| `gp normalize FILE` | GP-A body | Deterministic GP-A |
| `gp render FILE` | GP-A body | A JSON object with the human view and exact GP-A companion |
| `gp validate FILE [DICTIONARY]` | JSON envelope | Supplied envelope fields and canonical records as JSON |
| `gp compress FILE DICTIONARY` | GP-A body | GP-X body for the supplied dictionary |
| `gp expand FILE [DICTIONARY]` | JSON envelope | Exact canonical GP-A |
| `gp inspect FILE` | Dictionary JSON | Dictionary ID and digest as JSON |

Exit statuses are 0 for success, 1 for input, I/O or protocol errors, and 2 for invalid invocation. Errors are one diagnostic on standard error. Invalid input produces no record output. GP bodies are limited to 65,536 UTF-8 bytes. This binding limits envelope JSON to 1 MiB, dictionary JSON to 8 MiB and JSON nesting to 32 levels. Canonical dictionaries have the protocol's 1 MiB limit after decoding. Rust byte offsets are zero-based when the parser can provide them.

## Library and binding use

Use `gp_syntax::parse_a` and `encode_a` for the baseline format, `Dictionary::from_json` to verify and freeze local dictionary data, and `negotiate` to select exact context and pack versions. Use `Selection::validate_envelope` at a negotiated boundary, or `validate_envelope` when the application supplies the dictionary independently. A compressed body must travel in an envelope with its verified context. The ID and digest name the dictionary; the sender and pack fields remain supplied claims.

Run `cargo run --locked -p gp-syntax --example binding` for an offline example that negotiates GP-X, uses GP-A when context is unavailable, and renders the resulting records. A real binding supplies authenticated issuer identity, scope, replay policy, dictionary distribution and independently authorized execution. IDs are scoped to the authenticated issuer.

The human view preserves status, scope, uncertainty, units and references. Retain its canonical companion for review or re-use. For manual input, write GP-A and review both views. When prose is ambiguous, ask for clarification before encoding it. If a summary drops details, label it accordingly and retain the exact canonical companion. When a recipient cannot use GP-A, send the expanded human view with the exact values and authority claims intact.
