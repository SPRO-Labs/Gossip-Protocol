# Gossip Protocol

**Less talk. More meaning.**

Gossip Protocol (GP) is an open, domain-independent shorthand language for humans and AI agents. It is designed to make project communication faster to read, write, validate and transmit without losing meaningful information.

- **GP-H:** readable human-first shorthand.
- **GP-A:** compact, formally parseable agent shorthand.
- **GP-X:** further compression using explicitly shared, versioned dictionaries.

It is suitable for design reviews, research, engineering, manufacturing, financial analysis, operations, project management, software development and other collaborative work. Examples in this repository are entirely illustrative.

The open-source [Gossip network](https://github.com/SPRO-Labs/Gossip) can implement GP, but GP does not require any particular network, database, model or vendor.

**Status:** v0.1 experimental draft. No token savings, interoperability or production readiness are claimed until independently measured.

## Start here

| Resource | Purpose |
|---|---|
| [Quickstart](docs/QUICKSTART.md) | Write your first messages |
| [Specification](spec/GP-v0.1.md) | Normative rules, wire envelope, modes |
| [Communication modes](docs/MODES.md) | When to use each mode |
| [Workflow patterns](docs/WORKFLOWS.md) | Reviews, handoffs, decisions |
| [Envelope schema](spec/envelope.schema.json) | Machine-readable wire validation |
| [Negotiation](spec/NEGOTIATION.md) | Dictionary agreement and fallback |
| [Grammar](spec/grammar.ebnf) | Formal GP-A / GP-X syntax |
| [Core registry](spec/core-registry.json) | Machine-readable vocabulary |
| [Canonical model](spec/SEMANTICS.md) | Typed values and equivalence |
| [Domain packs](packs/README.md) | Extensible vocabulary |
| [Examples](examples/EXAMPLES.md) | Fictional, cross-domain workflows |
| [Security](docs/SECURITY.md) | Trust and approval boundaries |
| [Agent prompt](docs/AGENT-PROMPT.md) | Portable model instructions |
| [Benchmarks](docs/BENCHMARKS.md) | Real token and fidelity evaluation |
| [Rust architecture](docs/RUST-ARCHITECTURE.md) | Production implementation design |
| [Roadmap](ROADMAP.md) | Milestones and exit gates |
| [Contributing](CONTRIBUTING.md) | Review and change process |

## Try the reference oracle

Python 3.10+; standard library only. No network, model, or account is required.

```bash
python -m reference.gp parse 'obs inventory=120; dep dispatch=inspection'
python -m reference.gp human 'obs inventory=120; dep dispatch=inspection'
python -m unittest discover -s tests -v
```

The Python reference is an executable grammar/semantic oracle, not a production transport, automatic natural-language translator, or authorization engine. The Rust workspace implements GP-A, verified GP-X, strict envelopes, negotiation and human rendering. Run the conformance tests with `cargo test --workspace --locked` (Rust and Python 3 required). The [Rust CLI and SDK guide](docs/RUST-SDK.md) documents the offline commands and binding example.
