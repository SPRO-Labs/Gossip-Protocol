use gp_core::{Record, MAX_ATTR, MAX_BODY, MAX_DEPTH, MAX_RECORDS};
use gp_syntax::{encode_a, parse_a};
use serde::Deserialize;

#[derive(Deserialize)]
struct Positive {
    id: String,
    body: String,
    expected: Vec<Record>,
}

#[derive(Deserialize)]
struct Negative {
    id: String,
    body: String,
    code: String,
}

#[derive(Deserialize)]
struct Fixtures {
    a_valid: Vec<Positive>,
    a_invalid: Vec<Negative>,
}

#[test]
fn public_gp_a_fixtures() {
    let fixtures: Fixtures =
        serde_json::from_str(include_str!("../../../conformance/fixtures.json")).unwrap();
    for case in fixtures.a_valid {
        let parsed = parse_a(&case.body).unwrap_or_else(|error| panic!("{}: {error}", case.id));
        assert_eq!(parsed, case.expected, "{}", case.id);
        assert_eq!(parse_a(&encode_a(&parsed)).unwrap(), parsed, "{}", case.id);
    }
    for case in fixtures.a_invalid {
        assert_eq!(
            parse_a(&case.body).unwrap_err().code,
            case.code,
            "{}",
            case.id
        );
    }
}

#[test]
fn bounded_input() {
    let exact_body = format!("note x=\"{}\"", "a".repeat(MAX_BODY - 9));
    assert_eq!(exact_body.len(), MAX_BODY);
    assert!(parse_a(&exact_body).is_ok());
    assert_eq!(parse_a(&(exact_body + " ")).unwrap_err().code, "E_LIMIT");

    let records = vec!["note x=y"; MAX_RECORDS].join(";");
    assert_eq!(parse_a(&records).unwrap().len(), MAX_RECORDS);
    assert_eq!(
        parse_a(&(records + ";note x=y")).unwrap_err().code,
        "E_LIMIT"
    );

    let list = |depth| format!("note x={}y{}", "(".repeat(depth), ")".repeat(depth));
    assert!(parse_a(&list(MAX_DEPTH)).is_ok());
    assert_eq!(parse_a(&list(MAX_DEPTH + 1)).unwrap_err().code, "E_LIMIT");

    let attrs = |count| {
        let pairs = (0..count)
            .map(|i| format!("sample.k{i}=y"))
            .collect::<Vec<_>>();
        format!("note x=y{{{}}}", pairs.join(","))
    };
    assert!(parse_a(&attrs(MAX_ATTR)).is_ok());
    assert_eq!(parse_a(&attrs(MAX_ATTR + 1)).unwrap_err().code, "E_LIMIT");
}

#[test]
fn public_cross_domain_examples() {
    for line in include_str!("../../../examples/EXAMPLES.md").lines() {
        if !line.starts_with('|') {
            continue;
        }
        if let Some(body) = line.split('`').nth(1) {
            let records = parse_a(body).unwrap_or_else(|error| panic!("{body}: {error}"));
            assert_eq!(parse_a(&encode_a(&records)).unwrap(), records);
        }
    }
}

#[test]
fn canonical_encoding_keeps_a_full_body_within_limit() {
    let body = format!("note x=y;note y=\"{}\"", "a ".repeat((MAX_BODY - 18) / 2));
    assert_eq!(body.len(), MAX_BODY);
    let records = parse_a(&body).unwrap();
    let canonical = encode_a(&records);
    assert_eq!(canonical.len(), MAX_BODY);
    assert_eq!(parse_a(&canonical).unwrap(), records);
}
