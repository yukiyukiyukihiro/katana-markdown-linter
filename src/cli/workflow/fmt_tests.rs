use super::*;
use std::fs;

#[test]
fn format_file_reports_missing_input_and_config() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let missing = dir.path().join("missing.md");
    let mut session = ConfigSession::new(None);
    let mut policies = HashMap::new();
    let error = format_file(&missing, &Cli::default(), &mut session, &mut policies)
        .expect_err("missing file should fail");
    assert_eq!(error[0].kind, "filesystem");
    let file = dir.path().join("doc.md");
    fs::write(&file, "# Title\n").expect("document");
    let config = dir.path().join("missing.json");
    let cli = Cli {
        config: Some(config),
        ..Cli::default()
    };
    let error = format_file(
        &file,
        &cli,
        &mut ConfigSession::new(cli.config.as_deref()),
        &mut HashMap::new(),
    )
    .expect_err("missing config should fail");
    assert_eq!(error[0].kind, "config");
}

#[test]
fn write_formatted_file_reports_diff_and_persists_content() {
    let dir = tempfile::tempdir().expect("temporary directory");
    let file = dir.path().join("doc.md");
    fs::write(&file, "before\n").expect("document");
    assert!(write_formatted_file(&file, "before\n", "after\n", true).unwrap());
    assert_eq!(fs::read_to_string(&file).unwrap(), "after\n");
    assert!(!write_formatted_file(&file, "after\n", "after\n", false).unwrap());
}

#[test]
fn format_write_failure_reports_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let errors = write_formatted_file(dir.path(), "before", "after", false).unwrap_err();
    assert_eq!(errors[0].kind, "filesystem");
    assert_eq!(errors[0].path.as_deref(), dir.path().to_str());
}

#[test]
fn format_file_preserves_heading_syntax_and_normalizes_line_endings() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("doc.md");
    fs::write(&file, "#Title\r\nParagraph\n\n\n").unwrap();
    let mut policies = HashMap::new();
    let formatted = format_file(
        &file,
        &Cli::default(),
        &mut ConfigSession::new(None),
        &mut policies,
    )
    .unwrap();
    assert!(formatted.changed);
    assert_eq!(fs::read_to_string(&file).unwrap(), "#Title\nParagraph\n");
}

#[test]
fn incompatible_layout_options_are_reported_without_changing_input() {
    let dir = tempfile::tempdir().unwrap();
    let cycle_file = dir.path().join("cycle.md");
    let original = "# Title\nParagraph\n";
    fs::write(&cycle_file, original).unwrap();
    let config = dir.path().join("cycle.json");
    fs::write(
        &config,
        r#"{"default":true,"MD012":{"maximum":0},"MD022":true}"#,
    )
    .unwrap();
    let error = format_file(
        &cycle_file,
        &Cli {
            config: Some(config.clone()),
            ..Cli::default()
        },
        &mut ConfigSession::new(Some(&config)),
        &mut HashMap::new(),
    )
    .unwrap_err();
    assert_eq!(error[0].kind, "rule");
    assert!(error[0].message.contains("cycle"));
    assert_eq!(fs::read_to_string(cycle_file).unwrap(), original);
}

#[test]
fn invalid_settings_do_not_write_layout_edits() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("text.md");
    fs::write(&file, "Text\n\n\n").unwrap();
    fs::write(
        dir.path().join(".markdownlint.json"),
        r#"{"MD003":{"style":"invalid"}}"#,
    )
    .unwrap();
    let errors = format_file(
        &file,
        &Cli::default(),
        &mut ConfigSession::new(None),
        &mut HashMap::new(),
    )
    .unwrap_err();
    assert_eq!(errors[0].kind, "config");
    assert_eq!(fs::read_to_string(file).unwrap(), "Text\n\n\n");
}
