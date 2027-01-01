# Benchmark protocol

GP is an experiment in communication efficiency, not a promise that visually shorter text uses fewer model tokens.

## Dataset
Build public fictional or openly licensed prompts in software, semiconductor terminology, engineering, manufacturing, science, finance, operations, legal/business coordination, education and general planning. Include updates, multi-step decisions, reviews, handoffs, source pointers, uncertainty, negative results, missing fields, and security-sensitive distinctions. No proprietary workflows or private samples. Split by project scenario, not random message fragments; hold out domains and diverse languages. Store paired original, H/A/X, dictionary, canonical records, and independent assessor rubric.

## Measure
- Actual input and output tokens using pinned model/tokenizer version (including message framing, prompt, instructions, dictionary setup/resends and expansions).
- End-to-end time: encode, tokenize, transmit, decode, tool/agent processing, human review, retries.
- Semantic equivalence of typed fields, exact numbers/units, dependencies and evidence.
- Task completion and incorrect action rate; separate failures in negation, permissions, status, mixed units and missing information.
- Human effort (reading time, correction rate, comprehension accuracy) vs plain English and compact structured JSON.
- Wire bytes and compressed bytes separately from model tokens; neither substitutes for token count.

## Experimental design
Use paired same-meaning messages; randomize order and mode, pre-register acceptance thresholds, report sample counts, per-domain distributions, confidence intervals, tokenizer revision and hardware. Compare against both concise natural-language and canonical JSON baselines. Report costs separately for cold and warmed context plus break-even messages for dictionary setup. Measure long-tail cases; do not drop failures.

Compression ratio = 1 - (GP total tokens / baseline total tokens). Report negative savings too. Only report savings for cases satisfying fidelity gate; score failed conversions separately. No assumed compression percentages in the specification.

Proposed acceptance gate for stable v1: 100% deterministic corpus round trips; no permission/negation/critical-number errors in the adversarial suite; independent implementations agree; at least 95% task-equivalent interpretation in a held-out evaluation with clear error breakdown; positive token savings on several tokenizer families and domains. These are goals, not measurements.

## Pilot utility

Run `python -m tools.benchmark --tokenizer-file /path/to/pinned/tokenizer.json` with the optional operator-installed tokenizers package. It loads a local tokenizer only, records its SHA-256 and corpus digest, checks A/X equivalence, outputs per-message and aggregate body token counts, and separates one-time dictionary tokens. It does not measure model framing, reasoning quality, human reading speed, or transport latency; the nine-example corpus is a pilot, not enough to substantiate performance claims. No tokenizer measurements are published yet.
