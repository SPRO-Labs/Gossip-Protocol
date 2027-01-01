use gp_syntax::{encode_a, parse_a};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn generated_gp_a_matches_python_oracle() {
    let values = [
        "true",
        "false",
        "null",
        "\"null\"",
        "0",
        "-0.000",
        "1.00",
        "0.0001",
        "12.50[mm]",
        "-8.6 [m/s^2]",
        "((a,b),(),-2)",
        "\"résumé\"",
        "\"a ; { b }\"",
        "\"\\b\\f\\t\\n\\r\\u0000\\u001f\"",
    ];
    let mut bodies = Vec::new();
    for subject in ["x", "true", "\"東京\"", "\"a;b\""] {
        for value in values {
            for whitespace in [" ", "\r\n", "\t"] {
                bodies.push(format!(
                    "note{whitespace}{subject}={value}{{sample.tag={value}}}; obs count=1"
                ));
            }
        }
    }
    for value in [
        "0", "-0.000", "-0.001", "1.000", "1.0001", "0.99999", "true",
    ] {
        bodies.push(format!("obs count=1{{conf={value}}}"));
    }
    for suffix in [
        ".",
        "; observation",
        "{src=1}",
        "{sample.tag=$1}",
        "{src=a,src=b}",
    ] {
        bodies.push(format!("obs count=1{suffix}"));
    }

    let python = std::env::var_os("GP_PYTHON").unwrap_or_else(|| "python3".into());
    let oracle = r#"
import json
import sys
from reference.gp import GPError, encode_a, parse_a
answers = []
for body in json.load(sys.stdin):
    try:
        records = parse_a(body)
        answers.append({"records": records, "encoded": encode_a(records)})
    except GPError as error:
        answers.append({"error": error.code})
json.dump(answers, sys.stdout)
"#;
    let mut child = Command::new(python)
        .args(["-c", oracle])
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Python is required for differential conformance");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(&serde_json::to_vec(&bodies).unwrap())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let expected: Vec<Value> = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(bodies.len(), expected.len());
    for (body, expected) in bodies.iter().zip(expected) {
        let actual = match parse_a(body) {
            Ok(records) => json!({"encoded": encode_a(&records), "records": records}),
            Err(error) => json!({"error": error.code}),
        };
        assert_eq!(actual, expected, "{body:?}");
    }
}
