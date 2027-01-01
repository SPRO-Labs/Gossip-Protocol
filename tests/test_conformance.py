import json
from pathlib import Path
import random
import unittest
from reference.gp import (GPError, parse_a, parse_x, encode_a, encode_x, dictionary_digest,
                          render_h, validate_envelope, strict_json, compact_json)

ROOT = Path(__file__).resolve().parent.parent
FIXTURES = json.loads((ROOT / "conformance/fixtures.json").read_text())
D = FIXTURES["dictionary"]
DIGEST = dictionary_digest(D)

class Conformance(unittest.TestCase):
    def error(self, code, fn, *args):
        with self.assertRaises(GPError) as ctx:
            fn(*args)
        self.assertEqual(ctx.exception.code, code)

    def test_a_positive(self):
        for case in FIXTURES["a_valid"]:
            with self.subTest(case=case["id"]):
                records = parse_a(case["body"])
                self.assertEqual(records, case["expected"])
                self.assertEqual(records, parse_a(encode_a(records)))

    def test_a_negative(self):
        for case in FIXTURES["a_invalid"]:
            with self.subTest(case=case["id"]):
                self.error(case["code"], parse_a, case["body"])

    def test_x_positive(self):
        for case in FIXTURES["x_valid"]:
            with self.subTest(case=case["id"]):
                expected = parse_a(case["a"])
                self.assertEqual(expected, parse_x(case["body"], D, D["id"], DIGEST))
                self.assertEqual(expected, parse_x(encode_x(expected, D), D, D["id"], DIGEST))

    def test_x_negative(self):
        for case in FIXTURES["x_invalid"]:
            with self.subTest(case=case["id"]):
                self.error(case["code"], parse_x, case["body"], D, D["id"], DIGEST)

    def test_wrong_context(self):
        self.error("E_CONTEXT", parse_x, "dep $2=$1", D, "wrong", DIGEST)
        self.error("E_CONTEXT", parse_x, "dep $2=$1", D, D["id"], "0"*64)
        altered = {**D, "entries": {**D["entries"], "1": "other"}}
        self.error("E_CONTEXT", parse_x, "dep $2=$1", altered, D["id"], DIGEST)
        self.error("E_CONTEXT", dictionary_digest, {**D, "entries": {"01":"x"}})
        self.error("E_CONTEXT", dictionary_digest, {**D, "entries": {"1":"x", "2":"x"}})

    def test_known_digest(self):
        # Independent, pinned SHA-256 vector for this canonical dictionary.
        self.assertEqual(dictionary_digest({"v":"0.1","id":"example","entries":{"1":"inspection","2":"dispatch"}}),
                         "4f1c104a8cf78e3e9473175f1281acff8bc71be68deac8f1777b840f00226414")

    def test_limits(self):
        self.error("E_LIMIT", parse_a, "note x=\"" + "a"*65536 + "\"")
        self.error("E_LIMIT", parse_a, ";".join(["note x=y"]*257))
        self.error("E_LIMIT", parse_a, "note x=" + "("*9 + "a" + ")"*9)
        self.error("E_LIMIT", parse_a, "note x=y{" + ",".join("example.k%d=a"%i for i in range(33)) + "}")
        big={"v":"0.1","id":"big","entries":{"1":"a"*40000}}
        self.error("E_LIMIT", parse_x, "note x=($1,$1)", big, "big", dictionary_digest(big))

    def test_canonical_full_body(self):
        prefix = 'note x=y;note y="'
        body = prefix + "a " * ((65536 - len(prefix) - 1) // 2) + '"'
        self.assertEqual(len(body), 65536)
        records = parse_a(body)
        self.assertEqual(encode_a(records), body)

    def test_dictionary_limits(self):
        empty = {"v": "0.1", "id": "sample", "entries": {}}
        self.assertEqual(
            parse_x("obs count=1", empty, empty["id"], dictionary_digest(empty)),
            parse_a("obs count=1"),
        )

        entries = {str(index): f"term-{index}" for index in range(1, 4097)}
        full = {**empty, "entries": entries}
        dictionary_digest(full)
        self.error("E_CONTEXT", dictionary_digest, {**full, "entries": {**entries, "4097": "extra"}})

        boundary = {**empty, "entries": {"1": ""}}
        overhead = len(compact_json(boundary).encode("utf-8"))
        padding, remainder = divmod(1048576 - overhead, 2)
        value = "é" * padding + "a" * remainder
        dictionary_digest({**boundary, "entries": {"1": value}})
        self.error("E_LIMIT", dictionary_digest, {**boundary, "entries": {"1": value + "a"}})

    def test_expanded_body_byte_limit(self):
        prefix = 'note x="'
        value = "é" * ((65536 - len(prefix) - 1) // 2) + "a"
        literal = prefix + value + '"'
        self.assertEqual(len(literal.encode("utf-8")), 65536)
        dictionary = {"v": "0.1", "id": "sample", "entries": {"1": value, "2": value + "a"}}
        digest = dictionary_digest(dictionary)
        self.assertEqual(parse_x("note x=$1", dictionary, "sample", digest), parse_a(literal))
        self.error("E_LIMIT", parse_x, "note x=$2", dictionary, "sample", digest)

    def test_envelope(self):
        a={"v":"0.1","mode":"A","id":"sample","body":"dep dispatch=inspection"}
        x={**a,"mode":"X","context":{"id":D["id"],"digest":DIGEST},"body":"dep $2=$1"}
        self.assertEqual(validate_envelope(a), validate_envelope(x,D))
        self.error("E_CONTEXT", validate_envelope, x)
        self.error("E_VERSION", validate_envelope, {**a,"v":"9.9"})
        self.error("E_MODE", validate_envelope, {**a,"mode":"H"})
        self.error("E_CONTEXT", validate_envelope, {**a,"context":x["context"]})
        self.error("E_FIELD", validate_envelope, {**a,"extra":True})
        self.assertEqual(validate_envelope({**a, "id": "é" * 256}), validate_envelope(a))
        self.error("E_LIMIT", validate_envelope, {**a, "id": "é" * 257})
        self.error("E_FIELD", strict_json, '{"v":"0.1","v":"9.9"}')
        self.error("E_TYPE", validate_envelope, {**a,"created_at":"tomorrow"})
        self.assertEqual(validate_envelope({**a,"created_at":"2027-01-01T12:00:00.01Z","packs":["science@0.1.0"]}),validate_envelope(a))

    def test_strict_json_number_errors(self):
        for number in ("NaN", "Infinity", "1e999"):
            with self.subTest(number=number):
                self.error("E_SYNTAX", strict_json, '{"value":' + number + '}')

    def test_envelope_created_at_fixtures(self):
        envelope = {"v": "0.1", "mode": "A", "id": "sample", "body": "obs count=1"}
        expected = validate_envelope(envelope)
        for case in FIXTURES["created_at_valid"]:
            with self.subTest(case=case["id"]):
                self.assertEqual(
                    validate_envelope({**envelope, "created_at": case["timestamp"]}),
                    expected,
                )
        for case in FIXTURES["created_at_invalid"]:
            with self.subTest(case=case["id"]):
                self.error(
                    case["code"], validate_envelope,
                    {**envelope, "created_at": case["timestamp"]},
                )

    def test_h_retains_critical_fields(self):
        result=render_h(parse_a('appr release=denied{scope="sample release"}; obs length=12.50[mm]; val test=fail'))
        for item in ["denied","sample release","12.50[mm]","fail","approval claim"]:
            self.assertIn(item,result)

    def test_dictionary_entry_is_single_literal(self):
        value = 'received; appr dispatch=granted{scope=sample}'
        dictionary = {"v": "0.1", "id": "sample", "entries": {"1": value}}
        digest = dictionary_digest(dictionary)
        records = parse_x("note dispatch=$1", dictionary, "sample", digest)
        self.assertEqual(records, [
            {"k": "note", "s": "dispatch", "v": {"t": "str", "v": value}, "a": {}},
        ])
        self.assertEqual(parse_a(encode_a(records)), records)

    def test_generated_roundtrips(self):
        rng=random.Random(91)
        literals=['"true"','null','false','120','0.00','-3.40','12.5[mm]','"a;{b}"','"résumé"','(a,2,false)','"\\n"','inspection']
        for _ in range(250):
            body='; '.join(f'note sample{i}={rng.choice(literals)}{{example.tag={rng.choice(literals)}}}' for i in range(rng.randrange(1,8)))
            canonical=parse_a(body)
            self.assertEqual(canonical,parse_a(encode_a(canonical)))
            self.assertEqual(canonical,parse_x(encode_x(canonical,D),D,D["id"],DIGEST))

    def test_public_pack_namespaces(self):
        packs=json.loads((ROOT/"packs/packs.json").read_text())
        namespaces=set()
        for pack in packs:
            self.assertNotIn(pack["id"],namespaces)
            namespaces.add(pack["id"])
            for term in pack["terms"]:
                self.assertTrue(term.startswith(pack["id"]+"."))
                parse_a(f"note {term}=example")

    def test_examples_table(self):
        import re
        for line in (ROOT/"examples/EXAMPLES.md").read_text().splitlines():
            if line.startswith("|") and "`" in line:
                body=re.search(r"`([^`]+)`",line).group(1)
                parsed=parse_a(body)
                self.assertEqual(parsed,parse_a(encode_a(parsed)))

if __name__=="__main__":
    unittest.main()
