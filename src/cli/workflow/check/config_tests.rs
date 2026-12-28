use super::*;
use std::fs;

#[test]
fn missing_explicit_config_becomes_a_config_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing.json");
    let errors = collect_config_validation_errors(&[], &mut ConfigSession::new(Some(&path)));
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].kind, "config");
    assert_eq!(errors[0].message_id, "config.error");
}

#[test]
fn blocking_error_policy_ignores_only_validation_errors() {
    let report = CliReport {
        command: "check",
        files: Vec::new(),
        errors: vec![CliError::config(Path::new("x"), "invalid".into())],
        summary: Default::default(),
    };
    assert!(has_blocking_errors(&report, true));
    assert!(has_blocking_errors(&report, false));
}

#[test]
fn discovery_records_bad_files_and_keeps_checking_other_directories() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("doc.md");
    std::fs::write(dir.path().join(".markdownlint.json"), "{").unwrap();
    let errors = collect_config_validation_errors(
        std::slice::from_ref(&file),
        &mut ConfigSession::new(None),
    );
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].path.as_deref(), file.to_str());
    assert_eq!(errors[0].kind, "config");
}

#[test]
fn validation_errors_are_shared_per_config_source_and_deduplicated() {
    let dir = tempfile::tempdir().unwrap();
    let config = dir.path().join(".markdownlint.json");
    fs::write(&config, r#"{"MD003":{"style":"invalid"}}"#).unwrap();
    let first = dir.path().join("first.md");
    let second = dir.path().join("second.md");
    fs::write(&first, "# Title\n").unwrap();
    fs::write(&second, "# Title\n").unwrap();

    let errors = collect_config_validation_errors(&[first, second], &mut ConfigSession::new(None));
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].kind, "config");
    assert_eq!(errors[0].path.as_deref(), config.to_str());
    assert_eq!(errors[0].message_id, "config.invalid_enum_value");
}
