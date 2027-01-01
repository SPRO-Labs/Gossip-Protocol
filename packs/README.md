# Domain vocabulary packs

A pack contributes terms, not new grammar, technical instructions or private implementation details. All examples are fictional. Packs do not redefine core primitives; they describe namespaced subjects or metadata. Unrecognized packs are opaque data only.

| ID | Illustrative terminology |
|---|---|
| software | PR, build, test, release, review |
| semiconductor | design, layout, verification, timing, sign-off |
| manufacturing | batch, quality, supplier, inspection, shipment |
| science | experiment, specimen, hypothesis, replication, protocol |
| finance | forecast, estimate, cash flow, assumption, review |
| operations | owner, milestone, handoff, approval, delivery |
| general | task, objective, review, evidence, decision |
| design | draft, revision, feedback, sign-off |
| research | source, claim, evidence, finding, uncertainty |

The machine-readable packs.json declares each pack version and glossary. A pack revision must carry a semantic version. Use appropriately scoped names, e.g. `val semiconductor.verification=pass`; mere domain-name usage says nothing about actual design or confidential parameters.
