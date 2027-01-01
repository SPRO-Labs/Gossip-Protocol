# Canonical semantic model

The ordered canonical record list is the comparison oracle for losslessness.

```json
[
  {
    "k": "obs",
    "s": "stock",
    "v": {"t": "num", "v": "120"},
    "a": {"src": {"t": "str", "v": "urn:example:count:7"}}
  },
  {
    "k": "lim",
    "s": "stock",
    "v": {"t": "num", "v": "100"},
    "a": {"op": {"t": "str", "v": "ge"}}
  }
]
```

Value union:
- str: {"t":"str","v": string}
- num: {"t":"num","v": exact decimal lexeme}
- qty: {"t":"qty","v": exact decimal lexeme,"u": unit string}
- bool: {"t":"bool","v": boolean}
- null: {"t":"null"}
- list: {"t":"list","v":[typed values...]}

The subject s is a nonempty string. k is a core kind or namespaced extension; the map a contains attributes (empty if absent). No metadata defaults are inserted. Equality compares all fields and list/record order; map key order is irrelevant. Distinct numeric lexemes are retained even when numerically equal to preserve supplied precision. No hidden context, clock, inference, source retrieval or unit conversion is used in comparison.

## Core meanings and constraints

Read core-registry.json as the registry of known kinds/attributes. Core labels are intentionally terse. obs reports an observation; est reports an estimate; hyp presents a possibility; ev points to evidence; res reports an outcome; val records reported validation status (pass/fail/partial/untested/unknown); req defines a requirement; lim defines a bound; dep expresses dependency (subject needs value); gate expresses a prerequisite for allowing subject; risk reports a risk; obj defines intent; act requests or reports an action, with explicit state when available; ask requests information; ack acknowledges receipt only; dec records a decision as stated; appr explicitly reports approval status; auth expresses an authorization claim, never actual permission; ref points to a resource; note is supplementary text; rev requests or records review; chg reports a change; issue records an issue; next states a proposed next step; sup links supersession (subject replaces value).

Required constraints: val values must be one registered validation status; appr values must be requested, granted, denied, revoked or unknown, with nonempty scope metadata; auth values must be requested, granted, denied, revoked or unknown, with scope and authority metadata. dep/gate/sup values must be nonempty strings (one prerequisite per record). lim op if present must be one of eq, ne, lt, le, gt, ge. conf must be a num in [0,1]. src, scope, owner, authority, rev_id, state, basis, op, date, id, due, ev, why, via, target, unit and prio must be strings (nonempty for scope/authority). Priority prio is P0–P4 (local policy, not global meaning), or unknown. Preserve unrecognized qualified kinds and metadata keys with their exact names and typed values. Core parsing requires only their qualified spelling. An unrecognized kind or key that fails that spelling is E_FIELD. Domain interpretation requires the applicable vocabulary definition.

Use exact identifiers and explicit status. A GP message requesting approval is not approval. The envelope's sender is merely a claim even when approval state is granted; consumers must authenticate and independently authorize.

## Translation
- A -> canonical -> A: deterministic encoder emits smallest safe literal spelling, preserving exact semantic representation. Canonical implementation sorts attributes for stable rendering.
- X -> canonical -> A: dictionary resolution before semantic validation. A -> X replaces only allowed strings where exact mapping exists and encoding is worthwhile; no substring replacement.
- canonical -> H: stable descriptive labels, explicit values, metadata. H is a display form; arbitrary H -> A is not guaranteed mechanically reversible. Natural-language translation requires semantic verification and potentially human confirmation.

Examples: "false" vs false; 1.0 vs 1; missing vs null; approx or confidence never inferred. Negative val or changed data must never be presented as success.
