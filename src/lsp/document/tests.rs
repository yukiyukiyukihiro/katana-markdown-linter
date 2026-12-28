use super::*;

#[test]
fn edits_require_changes_and_a_forward_selection() {
    let settings = FormatOptions::default();
    let options = MarkdownFormatter::layout_lint_options();
    let no_edits = LspDocumentOps::formatting_edits_with_options("# Title\n", &settings, &options);
    assert_eq!(no_edits.unwrap(), json!([]));
    let empty = json!({"start":{"line":0,"character":1}, "end":{"line":0,"character":1}});
    let edits =
        LspDocumentOps::range_formatting_edits_with_options("abc  ", &empty, &settings, &options);
    assert_eq!(edits.unwrap(), json!([]));
    assert_eq!(severity_code(crate::Severity::Info), 3);
    assert_eq!(severity_code(crate::Severity::Error), 1);
}

#[test]
fn inconsistent_rule_parameters_surface_in_all_document_operations() {
    let checks = crate::LintSession::default();
    let uri = "untitled:table";
    let content = "| h |\n|---|\n";
    let mut options = LintOptions::default();
    let rule = options.rules.entry("MD060".into()).or_default();
    rule.enabled = true;
    rule.properties.insert("style".into(), "invalid".into());
    let settings = FormatOptions::default();
    let range = json!({"start":{"line":0,"character":0}, "end":{"line":1,"character":1}});
    let errors = [
        LspDocumentOps::diagnostics(&checks, uri, content, &options),
        LspDocumentOps::code_actions(&checks, uri, content, &options),
        LspDocumentOps::formatting_edits_with_options(content, &settings, &options),
        LspDocumentOps::range_formatting_edits_with_options(content, &range, &settings, &options),
    ];
    for err in errors {
        let msg = err.unwrap_err();
        assert!(msg.contains("MD060"), "{msg}");
    }
}

#[test]
fn invalid_byte_ranges_do_not_generate_workspace_edits() {
    let text = "#Title\n";
    let mut diagnostics = crate::MarkdownLinter::lint(text, &LintOptions::default()).unwrap();
    let d = diagnostics
        .iter_mut()
        .find(|d| d.rule_id == "MD018")
        .unwrap();
    let positions = DiagnosticPositions::new(text);
    d.fix.as_mut().unwrap().range.start_line = 0;
    assert!(code_action("untitled:bad", &positions, d).is_none());
    d.line = 0;
    assert!(lsp_diagnostic(&positions, d).is_none());
    assert!(code_action("untitled:bad", &positions, d).is_none());
}
