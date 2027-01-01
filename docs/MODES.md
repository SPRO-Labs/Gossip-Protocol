# Choosing a mode

| Mode | Primary audience | Contract |
|---|---|---|
| H | People plus agents | Read quickly; preserve critical qualifiers; clarify ambiguity |
| A | Agents and tools | Deterministic parser, exact typed records |
| X | Agents with shared context | Verified dictionary, exact A equivalence |

Use H in approvals, decision summaries, review comments, reports, mixed-human project chat. Use A in tools, automated handoffs and machine-readable status. Use X for repeated high-volume messages, not one-off use: setup cost may outweigh compression. Always provide H/A expansion on request.

H example: "Review requested: design packet. Evidence: report 17. Release requires sign-off."
A body: `rev packet=requested{src="urn:example:report:17"}; dep release=signoff`.
X with exact agreed entries 1=packet and 2=urn:example:report:17: `rev $1=requested{src=$2}; dep release=signoff`.

Human-to-agent application: extract records, highlight ambiguity, check with user for consequential claims. Agent-to-human: expand every explicit field, use standard wording, do not hide failures, uncertainty, missing evidence or permissions. Humans may always demand the original text. When shortening long free-text, explicitly call the result a summary.

Do not optimize for a single tokenizer by pretending visually short text is token-efficient. Pick compact encodings based on measured multi-model cost, including context and negotiation.
