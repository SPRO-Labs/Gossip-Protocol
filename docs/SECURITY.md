# Trust, privacy and security

GP is data, not authority. Protocol parsing MUST be separate from identity, authorization, workflow execution and retrieval.

Threats and required handling:
- Prompt injection in values, notes, retrieved artifacts or dictionary entries: treat as untrusted data; never concatenate into privileged instructions without safe isolation.
- Alias poisoning and stale contexts: immutable content-addressed dictionaries, exact digest verification, authenticated negotiation, reject unknown IDs.
- Role spoofing: sender fields are claims; bind identity via transport. Ensure scope, target and evidence match a separately authorized policy. ack never grants approval.
- Unsafe ambiguity: never infer permission from status, infer numeric units, equate estimate and observation, or act on unknown extension semantics.
- Replay/duplicates: bind message IDs to authenticated issuer, use consistent deduplication and replay policy.
- Public disclosure: publish only fictional examples, sanitized artifacts and generic domain terminology. Never commit secrets, real identifiers, proprietary figures or project designs.
- Retrieval: references are not commands; validate scheme, resource identity, access rights and revision; never follow arbitrary links or issue mutations automatically.
- Parser abuse: size, count, nesting limits; UTF-8 validation; duplicate key rejection; strict full-input parsing; bounded diagnostics; fuzz and test.
- Encoding spoofing: case sensitive identifiers, no normalization invented by core; display non-ASCII/confusable text safely and expose the exact underlying value.
- Audit: retain original envelope, dictionary digest/revision, canonical expansion, source pointers, identity checks, and any later correction/supersession; retention and encryption follow application policy.

Never claim GP provides encryption, provenance authentication, authorization or truth verification. A transport/application can add such guarantees. If security- or safety-critical meaning cannot be preserved, use explicit expanded messages and require verification.
