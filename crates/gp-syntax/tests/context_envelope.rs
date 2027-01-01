use gp_syntax::{
    encode_a, encode_x, negotiate, parse_a, parse_x, validate_envelope, Dictionary, Offer,
};
use serde_json::{json, Value};

const EXAMPLE: &str = r#"{"v":"0.1","id":"example","entries":{"2":"dispatch","1":"inspection"}}"#;
const DIGEST: &str = "4f1c104a8cf78e3e9473175f1281acff8bc71be68deac8f1777b840f00226414";

fn fixtures() -> Value {
    serde_json::from_str(include_str!("../../../conformance/fixtures.json")).unwrap()
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

#[test]
fn public_dictionary_digest_and_alias_fixtures() {
    let fixtures = fixtures();
    let example = Dictionary::from_json(EXAMPLE).unwrap();
    assert_eq!(example.digest(), DIGEST);
    let dict = Dictionary::from_json(&fixtures["dictionary"].to_string()).unwrap();
    for case in fixtures["x_valid"].as_array().unwrap() {
        let expected = parse_a(text(&case["a"])).unwrap();
        let actual = parse_x(text(&case["body"]), &dict, dict.id(), dict.digest()).unwrap();
        assert_eq!(actual, expected, "{}", case["id"]);
        let encoded = encode_x(&actual, &dict);
        assert_eq!(
            parse_x(&encoded, &dict, dict.id(), dict.digest()).unwrap(),
            expected
        );
        assert_eq!(encode_a(&actual), encode_a(&expected));
    }
    for case in fixtures["x_invalid"].as_array().unwrap() {
        let error = parse_x(text(&case["body"]), &dict, dict.id(), dict.digest()).unwrap_err();
        assert_eq!(error.code, text(&case["code"]), "{}", case["id"]);
    }
    assert_eq!(
        parse_x("dep $2=$1", &example, "example", &"0".repeat(64))
            .unwrap_err()
            .code,
        "E_CONTEXT"
    );
}

#[test]
fn negotiated_context_and_fallback() {
    let dictionaries = [Dictionary::from_json(EXAMPLE).unwrap()];
    let mut offer = Offer {
        versions: &["0.1"],
        modes: &["A", "X"],
        packs: &["science@0.2.0"],
        dictionaries: &[("example", DIGEST)],
    };
    let selection = negotiate(&offer, &["science@0.2.0"], &dictionaries).unwrap();
    let compressed = json!({
        "v":"0.1", "mode":"X", "id":"sample", "body":"dep $2=$1",
        "context":{"id":"example","digest":DIGEST}, "packs":["science@0.2.0"],
    });
    let mut plain = json!({"v":"0.1", "mode":"A", "id":"sample", "body":"dep dispatch=inspection"});
    assert_eq!(
        selection
            .validate_envelope(&compressed.to_string())
            .unwrap()
            .records,
        selection
            .validate_envelope(&plain.to_string())
            .unwrap()
            .records
    );
    let bad_digest = "0".repeat(64);
    let unavailable = [("example", bad_digest.as_str())];
    offer.dictionaries = &unavailable;
    let fallback = negotiate(&offer, &[], &dictionaries).unwrap();
    assert!(fallback.dictionary.is_none());
    assert_eq!(
        fallback
            .validate_envelope(&compressed.to_string())
            .unwrap_err()
            .code,
        "E_UNSUPPORTED"
    );
    assert!(fallback.validate_envelope(&plain.to_string()).is_ok());
    plain["packs"] = json!(["science@0.2.0"]);
    assert_eq!(
        fallback
            .validate_envelope(&plain.to_string())
            .unwrap_err()
            .code,
        "E_UNSUPPORTED"
    );
    let mut without_packs = compressed;
    without_packs.as_object_mut().unwrap().remove("packs");
    assert_eq!(
        fallback
            .validate_envelope(&without_packs.to_string())
            .unwrap_err()
            .code,
        "E_CONTEXT"
    );
}

#[test]
fn envelope_timestamp_and_adversarial_cases() {
    let fixtures = fixtures();
    let mut envelope = json!({"v":"0.1","mode":"A","id":"sample","body":"obs count=1"});
    for case in fixtures["created_at_valid"].as_array().unwrap() {
        envelope["created_at"] = case["timestamp"].clone();
        assert!(
            validate_envelope(&envelope.to_string(), None).is_ok(),
            "{}",
            case["id"]
        );
    }
    for case in fixtures["created_at_invalid"].as_array().unwrap() {
        envelope["created_at"] = case["timestamp"].clone();
        assert_eq!(
            validate_envelope(&envelope.to_string(), None)
                .unwrap_err()
                .code,
            text(&case["code"])
        );
    }
    for (raw, code) in [
        (
            r#"{"v":"0.1","\u0076":"0.1","mode":"A","id":"sample","body":"obs count=1"}"#,
            "E_FIELD",
        ),
        (
            r#"{"v":"9","mode":"A","id":"sample","body":"obs count=1"}"#,
            "E_VERSION",
        ),
        (
            r#"{"v":"0.1","mode":"H","id":"sample","body":"obs count=1"}"#,
            "E_MODE",
        ),
        (
            r#"{"v":"0.1","mode":"A","id":"sample","body":"obs count=1","packs":["science@0.2.0","science@0.2.0"]}"#,
            "E_FIELD",
        ),
        (
            r#"{"v":"0.1","mode":"X","id":"sample","body":"dep $2=$1","context":{"id":"example","id":"other"}}"#,
            "E_FIELD",
        ),
        (
            r#"{"v":"0.1","mode":"A","id":"sample","body":"obs count=1"} true"#,
            "E_SYNTAX",
        ),
    ] {
        assert_eq!(
            validate_envelope(raw, None).unwrap_err().code,
            code,
            "{raw}"
        );
    }
}

#[test]
fn unicode_dictionary_and_render_match_python() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };

    let dictionary = json!({"v":"0.1","id":"sample","entries":{
        "12":"école & 東京", "2":"true", "8":"control\n\u{0000}", "1":"inspection"
    }});
    let raw = r#"note "école & 東京"=("true","control\n\u0000",inspection); val inspection=fail"#;
    let python = std::env::var_os("GP_PYTHON").unwrap_or_else(|| "python3".into());
    let mut oracle = Command::new(python)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args([
            "-c",
            r#"
import json, sys
from reference.gp import dictionary_digest, encode_x, parse_a, render_h
data = json.load(sys.stdin)
records = parse_a(data["body"])
json.dump({
    "digest": dictionary_digest(data["dictionary"]),
    "x": encode_x(records, data["dictionary"]),
    "h": render_h(records),
}, sys.stdout)
"#,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    oracle
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&json!({"dictionary":dictionary, "body":raw})).unwrap())
        .unwrap();
    let result = oracle.wait_with_output().unwrap();
    assert!(result.status.success());
    let expected: Value = serde_json::from_slice(&result.stdout).unwrap();
    let dictionary = Dictionary::from_json(&dictionary.to_string()).unwrap();
    let records = parse_a(raw).unwrap();
    assert_eq!(dictionary.digest(), text(&expected["digest"]));
    let encoded = encode_x(&records, &dictionary);
    assert_eq!(encoded, text(&expected["x"]));
    assert_eq!(gp_syntax::render_h(&records), text(&expected["h"]));
    assert_eq!(
        parse_x(&encoded, &dictionary, dictionary.id(), dictionary.digest()).unwrap(),
        records
    );
}

#[test]
fn dictionary_and_expansion_boundaries() {
    let version = r#"{"entries":{"1":""},"id":"sample","v":"0.1"}"#;
    let value = "a".repeat(1_048_576 - version.len());
    let raw = json!({"v":"0.1","id":"sample","entries":{"1":value}}).to_string();
    assert_eq!(raw.len(), 1_048_576);
    let dictionary = Dictionary::from_json(&raw).unwrap();
    assert_eq!(
        parse_x(
            "note sample=$1",
            &dictionary,
            dictionary.id(),
            dictionary.digest()
        )
        .unwrap_err()
        .code,
        "E_LIMIT"
    );
    let too_large = raw.replacen(&value, &(value.clone() + "a"), 1);
    assert_eq!(
        Dictionary::from_json(&too_large).unwrap_err().code,
        "E_LIMIT"
    );

    for invalid in [
        r#"{"v":"0.1","id":"sample","entries":{"01":"word"}}"#,
        r#"{"v":"0.1","id":"sample","entries":{"1":"word","2":"word"}}"#,
    ] {
        assert_eq!(
            Dictionary::from_json(invalid).unwrap_err().code,
            "E_CONTEXT"
        );
    }
    let maximum = "a".repeat(65_536 - "note x=".len());
    let dictionary = Dictionary::from_json(
        &json!({"v":"0.1","id":"sample","entries":{"1":maximum,"2":maximum.clone() + "a"}})
            .to_string(),
    )
    .unwrap();
    let exact = parse_x(
        "note x=$1",
        &dictionary,
        dictionary.id(),
        dictionary.digest(),
    )
    .unwrap();
    assert_eq!(encode_a(&exact).len(), 65_536);
    assert_eq!(
        parse_x(
            "note x=$2",
            &dictionary,
            dictionary.id(),
            dictionary.digest()
        )
        .unwrap_err()
        .code,
        "E_LIMIT"
    );
}
