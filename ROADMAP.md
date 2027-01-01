# Roadmap

The experimental GP v0.1 draft was ratified on 2027-01-01 at [`39d77e1`](https://github.com/SPRO-Labs/Gossip-Protocol/tree/39d77e199d7ae9791d7144d21fb3a3f4eeed29d0). The ratified specification, grammar, registry and envelope schema are the baseline for the Rust implementation. Stable release gates remain below.

| Stage | Deliverable | Exit gate |
|---|---|---|
| 0 | Draft v0.1 spec, grammar, core registry, modes, packs, fictional examples | Maintainer review; no private data; spec contradictions resolved |
| 1 | Executable oracle and conformance corpus | Exact positive/negative and A/X round-trip tests; bounded parse; documented gaps |
| 2 | Production Rust workspace | Differential equivalence, fuzz/property tests, CI matrix, stable API |
| 3 | GP-H tooling and writer guides | Humans can inspect full meaning; translation accuracy and ambiguity handling measured |
| 4 | GP-X context negotiation | Independent digest verification, mismatch behavior, alias restrictions, audited break-even |
| 5 | Domain pack governance and interoperability | Namespaces, conflict tests, versioning; expanded cross-disciplinary examples |
| 6 | Token and human performance evidence | Pinned tokenizer comparisons, task fidelity, cold/warm costs, human comprehension |
| 7 | Public v0.x releases & integrations | Published conformance reports, CLI/SDK, opt-in integrations incl. open-source Gossip |
| 8 | Candidate v1.0 | Independent implementations agree; reproducible benchmarks and review of security/fidelity |

## Release criteria
- Normative spec, grammar, machine registry and conformance fixtures synchronized.
- All advertised conformance suites pass; no hidden data loss.
- Critical distinctions (approval, authorization, failed validation, numerical units, uncertainty, dependencies) survive every conversion.
- Public examples remain fictional and domain-neutral.
- No unmeasured performance claims.
- License, governance, extension policy and compatibility plan ratified before stable/public package release.

Open issues are for actual development work, including work that remains experimental. Rust is the intended production implementation; a small standard-library oracle is used to independently validate the language now.

## Implementation backlog

Each issue includes acceptance criteria. Suggested dependency order:

| Issue | Depends on |
|---|---|
| [[GP-01] Ratify v0.1 normative language and grammar](https://github.com/SPRO-Labs/Gossip-Protocol/issues/2) | Completed at `39d77e1` |
| [[GP-02] Build optimized Rust core and GP-A parser/encoder](https://github.com/SPRO-Labs/Gossip-Protocol/issues/1) | GP-01 |
| [[GP-03] Implement GP-X dictionary and verified context negotiation](https://github.com/SPRO-Labs/Gossip-Protocol/issues/3) | GP-01, GP-02 |
| [[GP-04] Implement strict envelope and integration boundaries](https://github.com/SPRO-Labs/Gossip-Protocol/issues/4) | GP-01, GP-02 |
| [[GP-05] Build human-first shorthand and reversible rendering tools](https://github.com/SPRO-Labs/Gossip-Protocol/issues/6) | GP-01, GP-02 |
| [[GP-06] Publish CLI and SDK integration contracts](https://github.com/SPRO-Labs/Gossip-Protocol/issues/5) | GP-02, GP-03, GP-04, GP-05 |
| [[GP-07] Expand public domain pack registry and governance](https://github.com/SPRO-Labs/Gossip-Protocol/issues/9) | GP-01 |
| [[GP-08] Expand conformance corpus and differential/fuzz CI](https://github.com/SPRO-Labs/Gossip-Protocol/issues/7) | GP-01; concurrent with GP-02, GP-03, GP-04 |
| [[GP-09] Measure real multi-model tokenizer efficiency](https://github.com/SPRO-Labs/Gossip-Protocol/issues/8) | GP-01, GP-03 |
| [[GP-10] Evaluate semantic fidelity and human reading/writing speed](https://github.com/SPRO-Labs/Gossip-Protocol/issues/11) | GP-01, GP-05, GP-09 |
| [[GP-11] Security, privacy and adversarial protocol review](https://github.com/SPRO-Labs/Gossip-Protocol/issues/10) | Concurrent with all implementation stages |
| [[GP-12] Decide public specification and code licensing](https://github.com/SPRO-Labs/Gossip-Protocol/issues/14) | Maintainer decision; can start now |
| [[GP-13] Prototype independent integration with the open-source Gossip network](https://github.com/SPRO-Labs/Gossip-Protocol/issues/13) | GP-02, GP-03, GP-04, GP-06 |
| [[GP-14] Release v0.x and define v1.0 compatibility criteria](https://github.com/SPRO-Labs/Gossip-Protocol/issues/12) | GP-01 through GP-13 |

The Python oracle and cross-domain conformance tests passed at the ratified revision. The Rust workspace includes GP-A, verified GP-X, strict envelopes, a human view with exact GP-A, and an offline CLI and binding example. Shared fixtures, Python differential tests, fuzz coverage and local benchmarks exercise the implementation. Core interfaces remain experimental. Model-token measurements, human studies, and an independently verified public Gossip network adapter remain open. License selection remains a maintainer decision before publication.
