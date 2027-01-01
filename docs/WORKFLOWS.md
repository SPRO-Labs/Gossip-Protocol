# Message patterns

The protocol is not tied to a particular project-management system. Use explicit IDs scoped by the integration and revisions of external evidence. All identifiers and examples here are fictional.

## Review (any domain)

H: Review requested for artifact 17, revision 2. Validation passed. Approval requested for review scope only.
A:
```gp
rev artifact.17=requested{rev_id="2"}; val artifact.17=pass; appr artifact.17=requested{scope="review only"}
```
Useful in a PR, design review, research review, operations review or document revision. The request does not authorize release.

## Handoff

```gp
obj task.17=complete; obs task.17=partial; dep task.17=review; act review=request{owner=reviewer}; ev task.17="urn:example:artifact:17"
```

## Decision record

```gp
dec option.b=selected{state=proposed,basis="review notes"}; ref decision="urn:example:decision:3"; next decision=verify
```
The stated decision is proposed, not approved. Do not infer a final decision until separately established.

## Progress and blocking

```gp
res milestone=partial; issue milestone=blocked{why="awaiting review"}; dep milestone=review; next review=request
```

## Plain-English fallback

If GP would obscure a complex nuance, use a quoted full explanation or attach an authoritative reference. For a non-equivalent summary, label it as a summary in H and never replace the original. 
