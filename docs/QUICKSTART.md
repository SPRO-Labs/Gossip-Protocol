# Quickstart

Choose H for human conversations, A for agent exchanges, X only after dictionary negotiation. Preserve meaning first. In summaries, include the original evidence pointer and distinguish proposed, reported, and verified information.

## H: human shorthand

> Objective: approve specimen review. Inspection passed. Release gated on sign-off. Owner: reviewer.

H is normal concise language; avoid cryptic punctuation and use explicit units. Do not treat H as an automatically exact encoding.

## A: agent shorthand

```gp
obj specimen="approve review"; val inspection=pass; dep release=signoff; act signoff=request{owner=reviewer}
```

Every record begins with a kind, then subject, =, and value. Use ; between records and optional {...} for attributes. Strings with spaces or punctuation use double quotes; numbers keep units in square brackets if needed.

```gp
obs width=12.50[mm]{src="urn:example:report:12"}; lim width=13[mm]{op=le}; val width=pass
```

## X: agreed aliases

Given dictionary entries 1=inspection and 2=release, A `dep release=inspection` becomes X `dep $2=$1`. Always carry dictionary ID and digest; a receiving application verifies it before interpretation. Never presume dictionary sharing.

## CLI

```bash
python -m reference.gp parse 'obs count=12; val review=pass'
python -m reference.gp human 'obs count=12; val review=pass'
python -m reference.gp normalize 'obs count=12; val review=pass'
```

Only use example identifiers, fictional values and placeholders in public contributions. GP does not designate any specific source of truth or authorize actions.
