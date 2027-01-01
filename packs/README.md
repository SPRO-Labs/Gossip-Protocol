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

## Registration and compatibility

Use `manifest.schema.json` for the manifest structure. Register one active version per namespace in `packs.json`. Each namespace is unique and every term starts with its exact namespace and a dot. The registry checks these cross-field rules and rejects duplicate JSON keys. A binding advertises the exact `name@version` identity and keeps definitions for replay where required.

Propose changes through repository review with a fictional example, a compatibility assessment and a conformance case. A patch version can clarify wording while preserving meaning. A compatible new term increments the minor version. Removal or a change in meaning requires a major version and migration guidance. Deprecate a term by documenting its replacement before removal. Preserve prior published definitions by revision and never repurpose an old identity. A consumer that lacks the applicable definition retains the term as opaque data and obtains clarification before acting on it.
