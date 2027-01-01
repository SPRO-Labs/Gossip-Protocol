# Roadmap

The project is specification-first; no release is declared stable yet.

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
