"""Validate the public pack registry against the manifest and cross-field rules."""

import json
from pathlib import Path
import re

from reference.gp import strict_json

ROOT = Path(__file__).resolve().parent


def validate_packs(packs):
    schema = json.loads((ROOT / "manifest.schema.json").read_text(encoding="utf-8"))
    properties = schema["items"]["properties"]
    namespace = re.compile(properties["id"]["pattern"])
    version = re.compile(properties["version"]["pattern"])
    qualified = re.compile(properties["terms"]["propertyNames"]["pattern"])

    if not isinstance(packs, list) or not packs:
        raise ValueError("expected a nonempty pack registry")
    seen = set()
    for pack in packs:
        if not isinstance(pack, dict) or set(pack) != set(schema["items"]["required"]):
            raise ValueError("invalid pack fields")
        name, revision, terms = pack["id"], pack["version"], pack["terms"]
        if not isinstance(name, str) or not namespace.fullmatch(name) or name in seen:
            raise ValueError("invalid or duplicate namespace")
        seen.add(name)
        if not isinstance(revision, str) or not version.fullmatch(revision):
            raise ValueError("invalid pack version")
        if not isinstance(terms, dict) or not terms:
            raise ValueError("expected nonempty term definitions")
        for term, description in terms.items():
            if not term.startswith(name + ".") or not qualified.fullmatch(term):
                raise ValueError("term is outside its pack namespace or malformed")
            if not isinstance(description, str) or not description.strip():
                raise ValueError("expected a nonempty term description")


if __name__ == "__main__":
    validate_packs(strict_json((ROOT / "packs.json").read_text(encoding="utf-8")))
