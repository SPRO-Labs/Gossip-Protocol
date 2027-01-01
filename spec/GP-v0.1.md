# Gossip Protocol v0.1 — normative draft

Status: ratified experimental draft. The [ratified baseline](https://github.com/SPRO-Labs/Gossip-Protocol/tree/39d77e199d7ae9791d7144d21fb3a3f4eeed29d0) contains the normative text and conformance corpus. MUST, MUST NOT, SHOULD, SHOULD NOT and MAY state requirements for interoperable implementations. Examples are illustrative and fictional; this specification defines communication, not procedures within any domain.

## 1. Scope and non-goals

GP expresses high-density collaborative messages independent of transport, infrastructure, project, natural language and model. It supports people and autonomous agents, from small updates to decisions, evidence, reviews, findings, handoffs, approval requests and status summaries. It is not an execution engine, encryption, a database, a universal ontology, or a replacement for authoritative records. It MUST NOT be interpreted as permission to execute an action.

## 2. Modes

* GP-H: concise readable labels and prose. A deterministic renderer from canonical records MUST retain every explicit field; a human may choose informal prose, but conversion of ambiguous prose to typed records MUST request clarification or mark what cannot be determined. H text is not a normative machine wire syntax.
* GP-A: normative compact ASCII-delimited text with Unicode strings. Parse using grammar.ebnf; no unstated context is required to parse the core. Interpretation of a domain term still requires that domain's relevant definitions. Plain-text snippets are valid body examples but wire-level exchange requires an envelope.
* GP-X: GP-A syntax plus $N aliases for string-valued subjects and values (including nested list elements or metadata values). Kinds, metadata keys, units, booleans, numeric values and authorization-critical states MUST NOT be aliased. A context dictionary is mandatory, immutable and identified by digest. X decoding MUST fail closed on unknown or mismatching context; send A instead if negotiation fails.

## 3. Message envelope

For interoperability the JSON object in envelope.schema.json is the baseline. Transport bindings MAY provide equivalent typed envelopes; values MUST match the canonical semantics. Encoding is UTF-8, no BOM. Required fields: v ("0.1"), mode ("A" or "X"), id (opaque unique string scoped to the issuing principal), body (record text). X also requires context (id and SHA-256 digest); A MUST NOT carry it. Optional thread, reply_to, sender, recipient, created_at (RFC 3339 date-time, excluding leap seconds) and packs provide correlation, claims of identity and vocabulary references. ID is at most 256 Unicode scalar values. A claimed sender is not authenticated identity.

An implementation MUST reject unknown versions/modes, malformed envelopes, duplicate JSON keys, unknown envelope fields, bodies over 65536 UTF-8 bytes, more than 256 records, more than 32 attributes per record or nesting depth above 8. Negotiate new envelope fields before using them. Body vocabulary follows the extension rules in §8. An application MAY enforce tighter resource constraints, reporting a clear error. It MUST NOT silently discard data.

`created_at` follows [RFC 3339 §§5.6–5.7](https://www.rfc-editor.org/rfc/rfc3339.html#section-5.6) with leap seconds excluded. Validate the original spelling before conversion. Use ASCII digits, a valid Gregorian day in a four-digit year, a `T` or `t` separator, and hour/minute/second fields in 00–23/00–59/00–59. A fractional part consists of a dot followed by one or more digits. A zone is required. Use `Z`, `z`, or a signed `HH:MM` offset with hours in 00–23 and minutes in 00–59. A body record’s `date` and `due` attributes are strings as stated by the author and have no implicit time zone or format.

The envelope schema describes the JSON structure. Implementations MUST additionally enforce the protocol rules for UTF-8 byte limits, duplicate keys, Gregorian dates and the exclusion of leap seconds.

Message IDs are scoped per authenticated issuer; do not infer global uniqueness. Idempotency, replay protection, delivery, expiry, confidentiality, authentication, retention, and access control are the responsibility of transport/application bindings.

## 4. Body and records

See grammar.ebnf. The abstract record is (kind, subject, typed value, metadata), ordered in a nonempty list. ASCII space, tab, line feed and carriage return are whitespace outside quoted strings. At least one of these characters MUST separate kind and subject. Semicolon separates records; optional terminal semicolon is allowed. Comments are not part of grammar. No operator precedence or implicit mathematics: expressions are quoted data, or structured records.

Example:

    obs stock=120{src="urn:example:count:7"}; lim stock=100{op=ge}; dep dispatch=inspection

Core kinds and common fields are registered in core-registry.json. Metadata keys are unique within a record. Core kinds and keys are unqualified. Extension kinds and keys MUST use the qualified spelling defined in §8. Domain packs cannot redefine core names or grammar.

## 5. Typed values

Strings: bare words are strings except true, false, null. Any text can be a JSON-style quoted string; literal control characters, unpaired surrogates and invalid Unicode are rejected. Bare tokens are ASCII only. Decimal numbers have no exponent or leading plus/zero; preserve their exact lexeme including trailing zeroes. No implicit rounding, conversion or float normalization. Quantities are number immediately followed by [unit], optionally separated by whitespace; units are case sensitive opaque symbols. No inferred units or currency. Lists are ordered and support nested values. Quantity arithmetic and domain unit validation are outside the core. A string "8" is not the number 8.

Uncertainty: use explicit metadata (e.g. conf=0.8, uncert=0.5[mm], basis="measurement"). conf is an exact decimal from 0 to 1; it is a stated assessment, not established truth. Distinguish missing fields, explicit null, zero and false. Quoted text may include any permitted Unicode.

## 6. Semantic safety

Every record has one declared kind. req means a requirement, obs a reported observation, est an estimate, hyp a hypothesis, val a reported validation outcome, dec a stated decision, appr a claimed approval. They MUST NOT be silently interchanged. A record alone proves none of these. Approval status requires explicit evidence, scope and independent permission checking; ack is never approval. A dependency is always directed from subject to prerequisite (dep subject=prerequisite). lim.op sets a comparison relation; no comparison implied if absent. A source URI is a pointer, not proof. Do not infer facts from omitted fields or expand references with invented text.

An application MUST preserve explicit values, kind, direction, metadata, qualifiers, reference identity, order, and numeric lexemes on conversion. If a human shorthand drops any critical data, mark it a non-equivalent summary rather than a lossless encoding. Details in SEMANTICS.md.

## 7. GP-X dictionaries

Dictionary JSON has exactly v, id and entries; v is "0.1"; entries maps positive decimal strings with no leading zero to nonempty strings; unique values. A dictionary MAY contain zero entries. The inclusive limits are 4096 entries and 1048576 bytes for the entire canonical UTF-8 dictionary JSON object, including the ID and structure. The encoded X body and its canonical A expansion MUST each satisfy the UTF-8 body byte limit. Every alias is $ followed by a valid ID; alias expands once to a string, never executable syntax or nested alias. Alias resolution is contextual (only permitted string slots). Disallow aliases in values of the appr, auth and val record kinds, in metadata state, scope, authority and op, and in subjects of appr and auth. The literal value "$1" is a quoted string. A dictionary entry that equals "true" expands to string true, not boolean true.

Digest: SHA-256 of UTF-8 canonical dictionary JSON, with keys sorted lexicographically (ASCII object keys), no insignificant whitespace, non-ASCII characters emitted literally, JSON string escaping (quote, literal slash, backslash, U+0000–001F; standard short escapes for backspace, tab, newline, form feed and carriage return; other controls use lowercase hex). No duplicate keys or lone surrogates. Digest rendered lowercase 64 hex. The dictionary is identified by both id and digest; any change creates a different digest. Sender and receiver MUST agree on the exact dictionary and retain it for replay/audit. Dictionary updates require an explicit negotiated mechanism, never implicit mutation from arbitrary message contents.

Canonical example dictionary:
    {"entries":{"1":"inspection","2":"dispatch"},"id":"example","v":"0.1"}
GP-A: dep dispatch=inspection
GP-X: dep $2=$1

GP-X negotiation: advertise supported protocol versions, modes, relevant pack IDs and dictionary digests; select an exact mutual set; send an envelope with that context; receiver verifies digest and parses. Unknown context: reject, request A fallback or the authorized dictionary. Never apply a partially expanded record. Dictionary setup and lookup costs count in performance evaluation.

## 8. Extensions and references

Identifiers are case-sensitive. A qualified name consists of a namespace starting with an ASCII lowercase letter and continuing with ASCII lowercase letters, digits or hyphens, followed by a dot and a local name matching `name` in grammar.ebnf. Core parsers MUST preserve syntactically valid qualified kinds and keys as opaque data when their definitions are unavailable. Consumers MUST report unsupported vocabulary before relying on its meaning. A consumer that requires those semantics MUST refuse to act until it has the applicable definition. Each domain pack provides an ID, version, descriptions, type expectations, examples and test cases. It is a vocabulary, not a hidden change to syntax or approval semantics. Scoped project aliases must never leak across projects. The envelope pack list declares exact name@version. A reference may be any explicit URI or identifier scoped by an application; include stable revision or digest when citing a changing artifact. A bare ticket number is only meaningful within an explicitly identified project. Consumers MUST keep the application scope when resolving a local identifier. If the scope is missing or ambiguous, retain the identifier as written and request clarification before resolving it. Implementations MUST NOT fetch arbitrary references automatically without authorization and validation.

## 9. Error and fallback

At minimum distinguish E_SYNTAX, E_VERSION, E_MODE, E_LIMIT, E_CONTEXT, E_ALIAS, E_FIELD, E_TYPE, E_SEMANTICS and E_UNSUPPORTED. Reject entire malformed messages atomically; never execute or store their partial meaning as verified. Report location when possible; avoid echoing secrets. GP-H can convey a concise error to people. Unavailable context or unsupported compression -> resend GP-A; ambiguous human text -> ask, not guess.

## 10. Conformance and versioning

An implementation claims GP-A conformance only after all A positive/negative fixtures and lossless parse-render-parse tests pass. GP-X conformance additionally requires exact context verification, alias restrictions, wrong-context tests and A equivalence. H rendering requires every canonical field to be present without inferred truth. Publish implementation/version, corpus revision, supported packs and known gaps. No token-reduction claim is normative: benchmark actual tokenizers plus semantic fidelity. A breaking grammar/semantic change requires a new protocol version and migration tests. Unknown versions are not best-effort interpreted.
