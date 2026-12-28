use super::*;

#[test]
fn check_errors_distinguish_config_failures_from_invalid_rule_properties() {
    let dir = tempfile::tempdir().unwrap();
    let path = &dir.path().join("table.md");
    fs::write(path, "| h |\n|---|\n").unwrap();
    let err = check_file(path, Err("missing config".into()), None, None).unwrap_err();
    assert_eq!(err.kind, "config");
    let mut prepared = ConfigSession::new(None).load_for_path(path).unwrap();
    let options = &mut Arc::make_mut(&mut prepared).lint_options;
    let rule = options.rules.entry("MD060".into()).or_default();
    rule.enabled = true;
    rule.properties.insert("style".into(), "invalid".into());
    let err = check_file(path, Ok(prepared), None, None).unwrap_err();
    assert_eq!(err.kind, "rule");
    assert!(err.message.contains("MD060"));
}

#[test]
fn showing_a_diff_does_not_mask_a_write_failure() {
    let dir = tempfile::tempdir().unwrap();
    let fixed = FixedContent {
        content: "# Title\n".into(),
        diagnostics: vec![],
        applied_fixes: 1,
        fix_details: vec![],
    };
    let err = fixed_file_report(dir.path(), "#Title\n", fixed, true).unwrap_err();
    assert_eq!(err.kind, "filesystem");
    assert_eq!(err.path.as_deref(), dir.path().to_str());
}

#[test]
fn check_file_reports_non_converging_fixes_without_writing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cycle.md");
    fs::write(&path, "#Title\nParagraph\n").unwrap();
    let config_path = dir.path().join(".markdownlint.json");
    fs::write(
        &config_path,
        r#"{"default":true,"MD012":{"maximum":0},"MD022":true}"#,
    )
    .unwrap();
    let prepared = ConfigSession::new(None).load_for_path(&path).unwrap();
    let policy = UnsafeFixPolicy::default();
    let error = check_file(&path, Ok(prepared), Some((false, &policy)), None).unwrap_err();
    assert_eq!(error.kind, "rule");
    assert!(error.message.contains("cycle"));
    assert_eq!(fs::read_to_string(path).unwrap(), "#Title\nParagraph\n");
}
