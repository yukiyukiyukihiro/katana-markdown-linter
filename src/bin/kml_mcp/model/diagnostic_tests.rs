use super::*;
use katana_markdown_linter::{Fix, Range, Severity};
use std::collections::BTreeMap;

fn result(severity: Severity, safety: Option<FixSafety>) -> LintResult {
    LintResult {
        rule_id: "MD001".into(),
        rule_name: "heading".into(),
        message: "message".into(),
        message_id: "rule.message".into(),
        message_params: BTreeMap::new(),
        severity,
        line: 1,
        column: 1,
        end_line: 1,
        end_column: 2,
        fix: safety.map(|safety| Fix {
            range: Range::default(),
            replacement: String::new(),
            safety,
        }),
    }
}

#[test]
fn maps_all_severities_and_unsafe_fix_text() {
    assert_eq!(
        Diagnostic::from_result(result(Severity::Error, None), Locale::En).severity,
        "error"
    );
    assert_eq!(
        Diagnostic::from_result(result(Severity::Info, None), Locale::En).severity,
        "info"
    );
    let diagnostic = Diagnostic::from_result(
        result(Severity::Warning, Some(FixSafety::Unsafe)),
        Locale::En,
    );
    assert_eq!(diagnostic.fix.unwrap().safety, "unsafe");
}
