use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(command: &str, input: &str) -> Output {
    run_with(command, input, &[])
}

fn run_with(command: &str, input: &str, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_gp"))
        .args([command, "-"])
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn read_only_render_and_atomic_cli_error() {
    let body =
        "auth dispatch=denied{authority=reviewer,scope=\"sample review\"}; est length=12.50[mm]";
    let result = run("render", body);
    assert!(result.status.success());
    let display: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(display["a"], body);
    let human = display["human"].as_str().unwrap();
    for detail in [
        "authorization claim",
        "denied",
        "sample review",
        "reviewer",
        "12.50[mm]",
    ] {
        assert!(human.contains(detail));
    }
    let result = run(
        "validate",
        r#"{"v":"0.1","mode":"A","id":"sample","body":"obs count=1","created_at":"2026-01-01T00:00:00+00:60"}"#,
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8(result.stderr)
        .unwrap()
        .starts_with("E_TYPE:"));
}

#[test]
fn cli_commands_interoperate_with_a_local_dictionary() {
    let dict_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/dictionary.json"
    );
    let sample = include_str!("../../../examples/dictionary.json");
    let inspected = run("inspect", sample);
    assert!(inspected.status.success());
    let identity: serde_json::Value = serde_json::from_slice(&inspected.stdout).unwrap();

    let body = "dep dispatch=inspection";
    let normalized = run("normalize", body);
    assert!(normalized.status.success());
    assert_eq!(String::from_utf8_lossy(&normalized.stdout).trim_end(), body);

    let parsed = run("parse", body);
    assert!(parsed.status.success());
    let records: serde_json::Value = serde_json::from_slice(&parsed.stdout).unwrap();
    let compressed = run_with("compress", body, &[dict_path]);
    assert!(compressed.status.success());
    let encoded = String::from_utf8_lossy(&compressed.stdout);
    let envelope = serde_json::json!({
        "v":"0.1", "mode":"X", "id":"sample", "body":encoded.trim_end(),
        "context":identity,
    });
    let validated = run_with("validate", &envelope.to_string(), &[dict_path]);
    assert!(validated.status.success());
    let validated: serde_json::Value = serde_json::from_slice(&validated.stdout).unwrap();
    assert_eq!(validated["records"], records);
    let expanded = run_with("expand", &envelope.to_string(), &[dict_path]);
    assert!(expanded.status.success());
    assert_eq!(String::from_utf8_lossy(&expanded.stdout).trim_end(), body);
}
