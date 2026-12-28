use super::*;

#[test]
fn clean_stdin_report_returns_success() {
    let clean = FileReport {
        path: "<stdin>".into(),
        diagnostics: Vec::new(),
        applied_fixes: 0,
        fix_details: Vec::new(),
        changed: false,
    };
    assert_eq!(
        stdin_file_report("check", false, &Cli::default(), Locale::En, clean).unwrap(),
        0
    );
}

#[test]
fn stdin_rule_errors_produce_an_error_exit_for_check_and_fail_fix() {
    let mut options = crate::LintOptions::default();
    let rule = options.rules.entry("MD060".into()).or_default();
    rule.enabled = true;
    rule.properties.insert("style".into(), "invalid".into());
    let cli = Cli::default();
    let table = "| h |\n|---|\n";
    assert_eq!(
        stdin_lint("check", &cli, Locale::En, table, &options).unwrap(),
        2
    );
    let err = run_stdin_fix("fix", &cli, Locale::En, table.into(), options).unwrap_err();
    assert!(err.contains("MD060"));
}

#[test]
fn stdin_lint_accepts_clean_content_without_reading_process_stdin() {
    let options = crate::LintOptions::default();
    assert_eq!(
        stdin_lint("check", &Cli::default(), Locale::En, "# Title\n", &options).unwrap(),
        0
    );
}
