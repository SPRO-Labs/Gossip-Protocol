# Binding-level negotiation (non-normative example)

GP does not specify a network handshake. An integration should expose exact supported protocol revisions, modes, pack versions and dictionary identities. This example JSON uses placeholders and is not a mandatory on-wire negotiation format.

1. A peer advertises revision 0.1, A and X, plus supported pack versions and a list of authorized dictionary ID/digest pairs.
2. The other peer selects a mutual version and mode and verifies local availability and digest of the selected dictionary. A is the baseline fallback. Unknown semantics require explicit refusal or opaque storage, not guessing.
3. A message carries the negotiated revision and mode; X carries its exact context. An acknowledgment relates to its message ID and does not grant any execution permission.
4. If a digest is absent, unavailable or wrong, reject the entire X message without partially executing it. Ask for A or authorized dictionary distribution. Verify before retry.
5. Bind the identity, negotiation and approvals to the authenticated session as appropriate; never adopt a dictionary from untrusted message contents automatically. Retention and replay checks are integration duties.

Sample X wire envelope using a public demo dictionary (see conformance):

```json
{
  "v": "0.1",
  "mode": "X",
  "id": "demo-1",
  "body": "dep $2=$1",
  "context": {
    "id": "example",
    "digest": "4f1c104a8cf78e3e9473175f1281acff8bc71be68deac8f1777b840f00226414"
  }
}
```

Dictionary: `{"v":"0.1","id":"example","entries":{"1":"inspection","2":"dispatch"}}`. Equivalent GP-A body: `dep dispatch=inspection`.
