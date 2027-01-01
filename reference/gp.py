"""Dependency-free draft GP-A/GP-X grammar and semantic oracle."""
from __future__ import annotations

import argparse
from calendar import monthrange
from decimal import Decimal
from hashlib import sha256
import json
from pathlib import Path
import re
import sys

REGISTRY = json.loads((Path(__file__).resolve().parent.parent / "spec/core-registry.json").read_text())
KIND = REGISTRY["kinds"]
ATTR = REGISTRY["attributes"]
ENUM = REGISTRY["enums"]
NAME = re.compile(r"[A-Za-z][A-Za-z0-9_.-]*")
QUALIFIED = re.compile(r"[a-z][a-z0-9-]*\.[A-Za-z][A-Za-z0-9_.-]*")
DEC = re.compile(r"-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?")
UNIT = re.compile(r"[A-Za-z0-9%./^*_-]+")
ALIAS = re.compile(r"\$[1-9][0-9]*")
KEY = re.compile(r"[1-9][0-9]*")
DIGEST = re.compile(r"[0-9a-f]{64}")
PACK = re.compile(r"[a-z][a-z0-9-]*@[0-9]+\.[0-9]+\.[0-9]+")
RFC3339 = re.compile(
    r"([0-9]{4})-(0[1-9]|1[0-2])-([0-9]{2})"
    r"[Tt](?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]"
    r"(?:\.[0-9]+)?(?:[Zz]|[+-](?:[01][0-9]|2[0-3]):[0-5][0-9])"
)
WS = " \t\r\n"
MAX_BODY = 65536
MAX_RECORDS = 256
MAX_ATTR = 32
MAX_DEPTH = 8
MAX_DICT = 1048576
CRITICAL_KINDS = {"appr", "auth", "val"}
CRITICAL_KEYS = {"state", "scope", "authority", "op"}
STRING_KEYS = {"src", "scope", "owner", "authority", "rev_id", "state", "basis", "op", "date", "id", "due", "ev", "why", "via", "target", "unit", "prio"}

class GPError(ValueError):
    def __init__(self, code: str, message: str, offset: int | None = None):
        self.code = code
        self.offset = offset
        super().__init__(f"{code}: {message}" + (f" at character {offset}" if offset is not None else ""))

def fail(code, message, offset=None):
    raise GPError(code, message, offset)

def utf8(value):
    if not isinstance(value, str):
        fail("E_TYPE", "expected string")
    try:
        return value.encode("utf-8", errors="strict")
    except UnicodeEncodeError:
        fail("E_SYNTAX", "invalid Unicode scalar")

def compact_json(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"), allow_nan=False)

def strict_json(text):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                fail("E_FIELD", "duplicate JSON key")
            result[key] = value
        return result
    try:
        out = json.loads(text, object_pairs_hook=pairs, parse_constant=lambda _: fail("E_SYNTAX", "invalid JSON constant"))
        utf8(compact_json(out))
        return out
    except GPError:
        raise
    except (ValueError, RecursionError):
        fail("E_SYNTAX", "invalid JSON")

def dictionary_digest(dictionary):
    if not isinstance(dictionary, dict) or set(dictionary) != {"v", "id", "entries"} or dictionary["v"] != "0.1":
        fail("E_CONTEXT", "invalid dictionary shape or version")
    if not isinstance(dictionary["id"], str) or not dictionary["id"]:
        fail("E_CONTEXT", "invalid dictionary ID")
    entries = dictionary["entries"]
    if not isinstance(entries, dict) or len(entries) > 4096:
        fail("E_CONTEXT", "invalid dictionary entries")
    seen = set()
    for key, value in entries.items():
        if not isinstance(key, str) or not KEY.fullmatch(key) or not isinstance(value, str) or not value:
            fail("E_CONTEXT", "invalid entry")
        if value in seen:
            fail("E_CONTEXT", "duplicate dictionary string")
        seen.add(value)
    data = utf8(compact_json(dictionary))
    if len(data) > MAX_DICT:
        fail("E_LIMIT", "dictionary too large")
    return sha256(data).hexdigest()

def sval(value):
    return {"t": "str", "v": value}

class Parser:
    def __init__(self, body, dictionary=None):
        self.body = body
        if len(utf8(body)) > MAX_BODY:
            fail("E_LIMIT", "body too large")
        self.i = 0
        if dictionary is not None:
            dictionary_digest(dictionary)
        self.entries = None if dictionary is None else dictionary["entries"]
        self.decoder = json.JSONDecoder()
        self.alias_bytes = 0

    def error(self, message, code="E_SYNTAX"):
        fail(code, message, self.i)

    def ws(self):
        start = self.i
        while self.i < len(self.body) and self.body[self.i] in WS:
            self.i += 1
        return self.i - start

    def peek(self, literal):
        return self.body.startswith(literal, self.i)

    def take(self, literal):
        if self.peek(literal):
            self.i += len(literal)
            return True
        return False

    def require(self, literal):
        if not self.take(literal):
            self.error("expected " + literal)

    def match(self, regex):
        m = regex.match(self.body, self.i)
        if not m:
            return None
        self.i = m.end()
        return m.group()

    def name(self):
        token = self.match(NAME)
        if token is None:
            self.error("expected name")
        return token

    def quoted(self):
        try:
            value, end = self.decoder.raw_decode(self.body, self.i)
        except json.JSONDecodeError:
            self.error("invalid quoted string")
        utf8(value)
        self.i = end
        return value

    def alias(self, allowed):
        if self.entries is None or not allowed:
            self.error("alias not allowed in this position or mode", "E_ALIAS")
        token = self.match(ALIAS)
        if token is None or token[1:] not in self.entries:
            self.error("unknown or invalid alias", "E_ALIAS")
        value = self.entries[token[1:]]
        self.alias_bytes += len(utf8(value))
        if self.alias_bytes > MAX_BODY:
            self.error("expanded alias data exceeds limit", "E_LIMIT")
        return value

    def subject(self, kind):
        if self.peek('"'):
            subject = self.quoted()
        elif self.peek("$"):
            subject = self.alias(kind not in {"appr", "auth"})
        else:
            subject = self.name()
        if not subject:
            self.error("empty subject", "E_SEMANTICS")
        return subject

    def value(self, allowed=True, depth=0):
        if self.peek('"'):
            return sval(self.quoted())
        if self.peek("$"):
            return sval(self.alias(allowed))
        if self.take("("):
            if depth >= MAX_DEPTH:
                self.error("value nesting exceeds limit", "E_LIMIT")
            items = []
            self.ws()
            if not self.take(")"):
                while True:
                    items.append(self.value(allowed, depth + 1))
                    self.ws()
                    if self.take(")"):
                        break
                    self.require(",")
                    self.ws()
            return {"t": "list", "v": items}
        number = self.match(DEC)
        if number is not None:
            self.ws()
            if self.take("["):
                unit = self.match(UNIT)
                if not unit:
                    self.error("invalid unit")
                self.require("]")
                return {"t": "qty", "v": number, "u": unit}
            return {"t": "num", "v": number}
        name = self.name()
        if name in ("true", "false"):
            return {"t": "bool", "v": name == "true"}
        if name == "null":
            return {"t": "null"}
        return sval(name)

    def attrs(self, kind):
        out = {}
        self.ws()
        if not self.take("{"):
            return out
        self.ws()
        while True:
            name = self.name()
            if name in out:
                self.error("duplicate attribute", "E_FIELD")
            if len(out) >= MAX_ATTR:
                self.error("too many attributes", "E_LIMIT")
            self.ws()
            self.require("=")
            self.ws()
            out[name] = self.value(name not in CRITICAL_KEYS)
            self.ws()
            if self.take("}"):
                return out
            self.require(",")
            self.ws()

    def record(self):
        kind = self.name()
        if not self.ws():
            self.error("kind and subject must be separated")
        subject = self.subject(kind)
        self.ws()
        self.require("=")
        self.ws()
        value = self.value(kind not in CRITICAL_KINDS)
        attrs = self.attrs(kind)
        record = {"k": kind, "s": subject, "v": value, "a": attrs}
        validate_record(record)
        return record

    def parse(self):
        self.ws()
        out = []
        while True:
            if len(out) >= MAX_RECORDS:
                self.error("too many records", "E_LIMIT")
            out.append(self.record())
            self.ws()
            if self.i == len(self.body):
                return out
            self.require(";")
            self.ws()
            if self.i == len(self.body):
                return out

def validate_record(record):
    kind, subject, value, attrs = record["k"], record["s"], record["v"], record["a"]
    if kind not in KIND and not QUALIFIED.fullmatch(kind):
        fail("E_FIELD", "unknown unqualified record kind")
    for key, val in attrs.items():
        if key not in ATTR and not QUALIFIED.fullmatch(key):
            fail("E_FIELD", "unknown unqualified attribute")
        if key in STRING_KEYS and val["t"] != "str":
            fail("E_TYPE", "attribute must be string")
        if key in {"scope", "authority"} and not val["v"]:
            fail("E_SEMANTICS", "empty scope or authority")
    if kind == "val" and (value["t"] != "str" or value["v"] not in ENUM["validation"]):
        fail("E_SEMANTICS", "invalid validation status")
    if kind in {"appr", "auth"}:
        if value["t"] != "str" or value["v"] not in ENUM["approval"]:
            fail("E_SEMANTICS", "invalid approval or authorization status")
        if "scope" not in attrs or (kind == "auth" and "authority" not in attrs):
            fail("E_SEMANTICS", "explicit approval scope or authority required")
    if kind in {"dep", "gate", "sup"} and (value["t"] != "str" or not value["v"]):
        fail("E_SEMANTICS", "dependency or supersession requires one nonempty string")
    if "op" in attrs and attrs["op"]["v"] not in ENUM["comparison"]:
        fail("E_SEMANTICS", "unknown comparison")
    if "prio" in attrs and attrs["prio"]["v"] not in ENUM["priority"]:
        fail("E_SEMANTICS", "unknown priority")
    if "conf" in attrs:
        conf = attrs["conf"]
        if conf["t"] != "num" or not 0 <= Decimal(conf["v"]) <= 1:
            fail("E_SEMANTICS", "confidence must be a decimal between 0 and 1")
    return record

def parse_a(body):
    records = Parser(body).parse()
    return records

def parse_x(body, dictionary, expected_id, expected_digest):
    if not isinstance(expected_digest, str) or not DIGEST.fullmatch(expected_digest) or dictionary_digest(dictionary) != expected_digest or dictionary["id"] != expected_id:
        fail("E_CONTEXT", "dictionary ID or digest mismatch")
    records = Parser(body, dictionary).parse()
    if len(utf8(encode_a(records))) > MAX_BODY:
        fail("E_LIMIT", "expanded body too large")
    return records

def literal_string(value, subject=False):
    if NAME.fullmatch(value) and (subject or value not in {"true", "false", "null"}):
        return value
    return compact_json(value)

def encode_string(value, reverse, allowed=True, subject=False):
    literal = literal_string(value, subject)
    alias = reverse.get(value)
    # Character length is only a local heuristic, never a token-saving claim.
    return alias if allowed and alias is not None and len(alias.encode()) < len(literal.encode()) else literal

def encode_value(value, reverse, allowed=True):
    tag = value["t"]
    if tag == "str":
        return encode_string(value["v"], reverse, allowed)
    if tag == "num":
        return value["v"]
    if tag == "qty":
        return value["v"] + "[" + value["u"] + "]"
    if tag == "null":
        return "null"
    if tag == "bool":
        return "true" if value["v"] else "false"
    if tag == "list":
        return "(" + ",".join(encode_value(v, reverse, allowed) for v in value["v"]) + ")"
    fail("E_TYPE", "unknown canonical value")

def encode(records, reverse):
    out = []
    for rec in records:
        k, s, v, a = rec["k"], rec["s"], rec["v"], rec["a"]
        record = k + " " + encode_string(s, reverse, k not in {"appr", "auth"}, True) + "=" + encode_value(v, reverse, k not in CRITICAL_KINDS)
        if a:
            record += "{" + ",".join(key + "=" + encode_value(a[key], reverse, key not in CRITICAL_KEYS) for key in sorted(a)) + "}"
        out.append(record)
    result = "; ".join(out)
    return ";".join(out) if len(utf8(result)) > MAX_BODY else result

def encode_a(records):
    return encode(records, {})

def encode_x(records, dictionary):
    dictionary_digest(dictionary)
    reverse = {v: "$" + k for k, v in dictionary["entries"].items()}
    return encode(records, reverse)

def render_h(records):
    # Fully explicit stable display, not a natural-language inference engine.
    return "\n".join(f'{KIND.get(r["k"], r["k"])} [{r["k"]}]: {literal_string(r["s"], True)} = {encode_value(r["v"], {})}' +
        (" (" + ", ".join(key + "=" + encode_value(val, {}) for key, val in sorted(r["a"].items())) + ")" if r["a"] else "") for r in records)

def validate_envelope(envelope, dictionary=None):
    if not isinstance(envelope, dict):
        fail("E_TYPE", "expected envelope object")
    required = {"v", "mode", "id", "body"}
    optional = {"thread", "reply_to", "sender", "recipient", "created_at", "packs", "context"}
    if not required <= envelope.keys() or set(envelope) - required - optional:
        fail("E_FIELD", "missing or unknown envelope field")
    if envelope["v"] != "0.1":
        fail("E_VERSION", "unsupported version")
    if envelope["mode"] not in ("A", "X"):
        fail("E_MODE", "unsupported mode")
    for key in ("id", "body", "thread", "reply_to", "sender", "recipient", "created_at"):
        if key in envelope:
            if not isinstance(envelope[key], str) or not envelope[key]:
                fail("E_TYPE", "expected nonempty envelope string")
            utf8(envelope[key])
    if len(envelope["id"]) > 256:
        fail("E_LIMIT", "message ID too long")
    if "created_at" in envelope:
        timestamp = RFC3339.fullmatch(envelope["created_at"])
        if timestamp is None:
            fail("E_TYPE", "invalid date-time")
        year, month, day = map(int, timestamp.groups())
        if not 1 <= day <= monthrange(year, month)[1]:
            fail("E_TYPE", "invalid date-time")
    if "packs" in envelope:
        packs = envelope["packs"]
        if not isinstance(packs, list) or any(not isinstance(p, str) or not PACK.fullmatch(p) for p in packs) or len(set(packs)) != len(packs):
            fail("E_FIELD", "invalid pack list")
    if envelope["mode"] == "A":
        if "context" in envelope:
            fail("E_CONTEXT", "A must not carry dictionary context")
        return parse_a(envelope["body"])
    context = envelope.get("context")
    if not isinstance(context, dict) or set(context) != {"id", "digest"} or dictionary is None:
        fail("E_CONTEXT", "X requires verified dictionary")
    return parse_x(envelope["body"], dictionary, context["id"], context["digest"])

def main():
    p = argparse.ArgumentParser(description="GP 0.1 reference oracle")
    p.add_argument("command", choices=["parse", "normalize", "human", "digest", "envelope", "compress"])
    p.add_argument("input", help="GP-A body, JSON dictionary/envelope, or - to read stdin")
    p.add_argument("--dictionary", type=Path)
    args = p.parse_args()
    data = sys.stdin.read() if args.input == "-" else args.input
    try:
        dictionary = strict_json(args.dictionary.read_text(encoding="utf-8")) if args.dictionary else None
        if args.command == "digest":
            print(dictionary_digest(strict_json(data)))
            return
        records = validate_envelope(strict_json(data), dictionary) if args.command == "envelope" else parse_a(data)
        if args.command in ("parse", "envelope"):
            print(json.dumps(records, ensure_ascii=False, indent=2))
        elif args.command == "normalize":
            print(encode_a(records))
        elif args.command == "human":
            print(render_h(records))
        else:
            if dictionary is None:
                fail("E_CONTEXT", "compression requires --dictionary")
            print(encode_x(records, dictionary))
    except (GPError, OSError) as error:
        print(str(error), file=sys.stderr)
        sys.exit(1)

if __name__ == "__main__":
    main()
