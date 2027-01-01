from pathlib import Path
import unittest

from packs.validate import validate_packs
from reference.gp import GPError, parse_a, encode_a, strict_json


class PackManifest(unittest.TestCase):
    def test_public_registry(self):
        path = Path(__file__).resolve().parent.parent / "packs/packs.json"
        validate_packs(strict_json(path.read_text(encoding="utf-8")))

    def test_invalid_manifests(self):
        pack = {"id": "sample", "version": "0.1.0", "terms": {"sample.review": "review topic"}}
        for candidate in (
            [pack, {**pack, "version": "0.2.0"}],
            [{**pack, "version": "00.1.0"}],
            [{**pack, "terms": {"other.review": "review topic"}}],
            [{**pack, "terms": {"sample.9review": "review topic"}}],
            [{**pack, "terms": {"sample.review": " "}}],
        ):
            with self.subTest(candidate=candidate):
                with self.assertRaises(ValueError):
                    validate_packs(candidate)

    def test_duplicate_keys_and_opaque_roundtrip(self):
        with self.assertRaises(GPError):
            strict_json('{"sample.review":"first","sample.review":"second"}')
        records = parse_a("unknown.review item=queued{unknown.revision=1.00}")
        self.assertEqual(parse_a(encode_a(records)), records)
