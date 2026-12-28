use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(args)
        .output()
        .expect("kml should finish")
}

#[test]
fn japanese_help_topics_render_their_full_text() {
    for topic in [
        "check", "config", "fix", "fmt", "init", "lsp", "rule", "version",
    ] {
        let output = run(&["help", topic, "--locale", "ja"]);
        assert_eq!(output.status.code(), Some(0));
        let text = String::from_utf8_lossy(&output.stdout);
        assert!(
            text.contains("使い方:"),
            "missing Japanese usage for {topic}"
        );
    }
    let global = run(&["help", "--locale", "ja"]);
    assert!(String::from_utf8_lossy(&global.stdout).contains("コマンド:"));
}

#[test]
fn config_edges_report_json_and_missing_explicit_file() {
    let schema = run(&["config", "schema", "--format", "json"]);
    assert_eq!(schema.status.code(), Some(0));
    let value: serde_json::Value = serde_json::from_slice(&schema.stdout).expect("schema JSON");
    assert!(value.is_object());
    let file = run(&["config", "file", "--format", "json"]);
    let value: serde_json::Value = serde_json::from_slice(&file.stdout).expect("file JSON");
    assert!(value["path"].as_str().is_some());
    let missing = run(&[
        "config",
        "get",
        "--config",
        "/path/that/does/not/exist.json",
    ]);
    assert_eq!(missing.status.code(), Some(2));
    assert!(!missing.stderr.is_empty());
}
