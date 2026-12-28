use std::fs;
use std::process::Command;

#[cfg(unix)]
#[test]
fn declining_in_a_terminal_does_not_change_the_document() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("note.md");
    let original = "**Important**\n\nText\n";
    fs::write(&file, original).unwrap();
    let config = directory.path().join(".markdownlint.json");
    fs::write(config, r#"{"default":false,"MD036":true}"#).unwrap();
    for (answer, status, expected) in [("n", 1, original), ("y", 0, "# Important\n\nText\n")] {
        let result = Command::new("python3")
            .args([
                "-c",
                include_str!("cli_confirmation/terminal.py"),
                env!("CARGO_BIN_EXE_kml"),
                answer,
            ])
            .arg(&file)
            .output()
            .unwrap();
        assert_eq!(
            result.status.code(),
            Some(status),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stderr).contains("Apply unsafe fixes?"));
        assert_eq!(fs::read_to_string(&file).unwrap(), expected);
    }
}

#[test]
fn unsafe_mode_with_no_candidates_needs_no_prompt() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("good.md");
    fs::write(&file, "# Title\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(["fix", "--unsafe"])
        .arg(&file)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert!(output.stderr.is_empty());
    assert_eq!(fs::read_to_string(file).unwrap(), "# Title\n");
}

#[test]
fn init_rejects_invalid_locations_and_locales() {
    let dir = tempfile::tempdir().unwrap();
    let invoke = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_kml"))
            .args(args)
            .current_dir(dir.path())
            .output()
            .unwrap()
    };
    assert!(invoke(&["init"]).status.success());
    assert!(dir.path().join(".markdownlint.json").is_file());
    assert_eq!(
        invoke(&["init", "--config", "missing/path"]).status.code(),
        Some(2)
    );
    let err = invoke(&["check", "--locale", "zz"]);
    assert_eq!(err.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&err.stderr).contains("unsupported locale"));
}

#[test]
fn noninteractive_unsafe_fix_requires_explicit_consent() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("note.md");
    let original = "**Important**\n\nText\n";
    fs::write(&file, original).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(["fix", "--unsafe"])
        .arg(&file)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("require --yes"));
    assert_eq!(fs::read_to_string(file).unwrap(), original);
}

#[test]
fn missing_explicit_config_rejects_stdin() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_kml"))
        .current_dir(dir.path())
        .args(["check", "--stdin", "--config", "missing.json"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let message = [output.stdout, output.stderr].concat();
    assert!(String::from_utf8_lossy(&message).contains("missing.json"));
}
