"""Measure draft corpus against a pinned *local* tokenizer, no external fetch.
Usage from repository root:
  python -m tools.benchmark --tokenizer-file /path/to/tokenizer.json
Requires the optional 'tokenizers' package, installed by the operator.
This counts body text only and excludes model prompt/framing. NOT a full benchmark.
"""
import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
from reference.gp import parse_a, encode_x, parse_x, dictionary_digest, compact_json, encode_a

ROOT=Path(__file__).resolve().parent.parent

def main():
    p=argparse.ArgumentParser()
    p.add_argument("--tokenizer-file",required=True,type=Path)
    args=p.parse_args()
    try:
        import tokenizers
    except ImportError:
        p.error("optional tokenizers package must be installed by operator")
    tok=tokenizers.Tokenizer.from_file(str(args.tokenizer_file))
    def count(text):
        return len(tok.encode(text,add_special_tokens=False).ids)
    examples=json.loads((ROOT/"conformance/benchmark-corpus.json").read_text())
    # Fixed illustrative dictionary, not trained on the evaluation set.
    dictionary={"v":"0.1","id":"demo","entries":{"1":"inspection","2":"review","3":"requested","4":"manufacturing.shipment","5":"signoff","6":"urn:example:source:1"}}
    digest=dictionary_digest(dictionary)
    totals=Counter()
    rows=[]
    for case in examples:
        records=parse_a(case["a"])
        x=encode_x(records,dictionary)
        assert records==parse_x(x,dictionary,"demo",digest)
        modes={"english":case["english"],"human":case["human"],"a":encode_a(records),"x":x,"json":compact_json(records)}
        costs={mode:count(text) for mode,text in modes.items()}
        totals.update(costs)
        rows.append({"id":case["id"],"domain":case["domain"],"counts":costs})
    setup=count(compact_json(dictionary))
    print(json.dumps({"scope":"body-only pilot; excludes framing, model prompt, negotiation, retries, human/agent fidelity; no performance claim",
                      "tokenizer_sha256":sha256(args.tokenizer_file.read_bytes()).hexdigest(),"tokenizers_version":tokenizers.__version__,
                      "corpus_sha256":sha256((ROOT/"conformance/benchmark-corpus.json").read_bytes()).hexdigest(),"cases":rows,
                      "totals":dict(totals),"dictionary_tokens":setup,"x_with_one_dictionary":totals["x"]+setup},indent=2))
if __name__=="__main__":
    main()
