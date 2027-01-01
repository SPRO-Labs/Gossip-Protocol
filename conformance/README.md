# Conformance corpus

fixtures.json contains literal expected canonical records for A, invalid A/error pairs, and a verified dictionary with paired equivalent X/A messages and invalid X cases. The `created_at_valid` and `created_at_invalid` cases supply timestamp values for an otherwise valid A envelope. A valid timestamp preserves the parsed records. An invalid timestamp rejects the envelope with the given error code. Independent implementations should run these same fixture IDs and report results. Tests additionally check bounded resources, duplicate JSON keys, wrong context digests, envelope version errors, canonical round trips and public domain examples.

An implementation cannot claim conformance merely because it parsed these examples. Expand the corpus with independent generation, fuzzing, cross-language differential tests and adversarial semantic tests. Corpus cases are invented and contain no actual project information.
