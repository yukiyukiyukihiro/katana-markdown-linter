use std::fs;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &str) -> std::process::Output {
    run_bytes(args, input.as_bytes())
}

fn run_bytes(args: &[&str], input: &[u8]) -> std::process::Output {
    assert!(args.contains(&"--stdin"), "expected a stdin command");
    let mut child = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("kml binary should start");
    std::io::Write::write_all(child.stdin.as_mut().expect("stdin"), input)
        .expect("stdin should accept input");
    drop(child.stdin.take());
    child.wait_with_output().expect("kml should finish")
}

#[test]
fn check_stdin_reports_clean_violation_and_json() {
    let clean = run(&["check", "--stdin"], "# Title\n");
    assert_eq!(clean.status.code(), Some(0));
    assert!(clean.stdout.is_empty());
    let violation = run(&["check", "--stdin"], "#Title\n");
    assert_eq!(violation.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&violation.stdout).contains("MD018"));
    let json = run(&["check", "--stdin", "--format", "json"], "#Title\n");
    assert_eq!(json.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&json.stdout).expect("JSON report");
    assert_eq!(value["files"][0]["path"], "<stdin>");
}

#[test]
fn fix_stdin_reports_output_diff_json_and_unsafe_guard() {
    let fixed = run(&["fix", "--stdin"], "#Title\n");
    assert_eq!(fixed.status.code(), Some(0));
    assert_eq!(fixed.stdout, b"# Title\n");
    let diff = run(&["fix", "--stdin", "--diff"], "#Title\n");
    assert_eq!(diff.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&diff.stdout).contains("--- <stdin>"));
    let json = run(&["fix", "--stdin", "--format", "json"], "#Title\n");
    assert_eq!(json.status.code(), Some(0));
    assert!(serde_json::from_slice::<serde_json::Value>(&json.stdout).is_ok());
    let guard = run(&["fix", "--stdin", "--unsafe"], "# Heading\n");
    assert_eq!(guard.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&guard.stderr).contains("require --yes"));
}

#[test]
fn fmt_stdin_reports_output_diff_and_config_errors() {
    let formatted = run(&["fmt", "--stdin"], "# Title\n\n\n");
    assert_eq!(formatted.status.code(), Some(0));
    assert_eq!(formatted.stdout, b"# Title\n");
    let diff = run(&["fmt", "--stdin", "--diff"], "# Title\n\n\n");
    assert_eq!(diff.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&diff.stdout).contains("--- <stdin>"));
}

#[test]
fn fmt_stdin_reports_invalid_configs() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let dir = dir.path();
    let invalid = dir.join("invalid.json");
    fs::write(&invalid, "{\"MD999\":true}\n").expect("invalid config");
    let config = run(
        &[
            "fmt",
            "--stdin",
            "--config",
            invalid.to_str().expect("path"),
        ],
        "# Title\n",
    );
    assert_eq!(config.status.code(), Some(2));
    let output = format!(
        "{}{}",
        String::from_utf8_lossy(&config.stdout),
        String::from_utf8_lossy(&config.stderr)
    );
    assert!(output.contains("config"));
    let missing = run(
        &[
            "fmt",
            "--stdin",
            "--config",
            "/path/that/does/not/exist.json",
        ],
        "# Title\n",
    );
    assert_eq!(missing.status.code(), Some(2));
    let missing_output = format!(
        "{}{}",
        String::from_utf8_lossy(&missing.stdout),
        String::from_utf8_lossy(&missing.stderr)
    );
    assert!(missing_output.contains("config"));
}

#[test]
fn fmt_reports_invalid_glob_with_exit_two() {
    let glob = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(["fmt", "["])
        .stdin(Stdio::null())
        .output()
        .expect("kml should report the invalid glob");
    assert_eq!(glob.status.code(), Some(2));
    assert!(glob.stdout.is_empty());
    assert!(String::from_utf8_lossy(&glob.stderr).contains("glob"));
}

#[test]
fn stdin_rejects_invalid_utf8_before_linting() {
    let output = run_bytes(&["check", "--stdin"], b"# Title\n\xff");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("valid UTF-8"));
}
