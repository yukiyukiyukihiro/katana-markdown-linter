use katana_markdown_linter::rules::markdown::{
    helpers::RuleHelpers, stubs_regex, BrokenLinkRule, DiagnosticSeverity, HeadingIncrementRule,
    MarkdownLinterOps, MarkdownRule,
};
use std::path::Path;

#[test]
fn regex_rules_produce_byte_ranges_and_experimental_metadata() {
    for (rule, text, id) in [
        (
            &stubs_regex::RuleMD009 as &dyn MarkdownRule,
            "行  ",
            "MD009",
        ),
        (&stubs_regex::RuleMD010, "行\t", "MD010"),
    ] {
        assert_eq!(rule.id(), id);
        let meta = rule.official_meta().unwrap();
        assert_eq!(meta.code, id);
        assert!(!meta.properties.is_empty());
        let diagnostics = rule.evaluate(Path::new("note.md"), text);
        assert_eq!(diagnostics.len(), 1);
        let d = &diagnostics[0];
        assert_eq!(d.range.start_column, 4);
        assert_eq!(d.range.end_column, text.len() + 1);
        assert_eq!(d.rule_id, id);
    }
}

#[test]
fn diagnostics_include_locations_and_respect_the_global_switch() {
    let path = Path::new("note.md");
    let source = "# A\n\n### B\n";
    assert_eq!(RuleHelpers::get_heading_level("### B"), Some(3));
    let mut d = HeadingIncrementRule.evaluate(path, source).remove(0);
    for (severity, label) in [
        (DiagnosticSeverity::Info, "INFO"),
        (DiagnosticSeverity::Warning, "WARN"),
        (DiagnosticSeverity::Error, "ERROR"),
    ] {
        d.severity = severity;
        assert!(d
            .to_string()
            .starts_with(&format!("[{label}] MD001 note.md:3:1")));
    }
    assert!(MarkdownLinterOps::try_evaluate_all(
        path,
        source,
        false,
        &Default::default(),
        &Default::default()
    )
    .unwrap()
    .is_empty());
}

#[test]
fn memory_sources_have_no_local_link_base() {
    let rule = BrokenLinkRule;
    assert_eq!(rule.id(), "md-broken-link");
    assert!(rule.official_meta().is_none());
    for name in ["<memory>", "<stdin>"] {
        assert!(rule
            .evaluate(Path::new(name), "[missing](missing.md)")
            .is_empty());
    }
    let rules: Vec<Box<dyn MarkdownRule>> = vec![Box::new(rule)];
    let config = katana_markdown_linter::MarkdownLintConfig::new();
    assert!(config.validate(&rules).is_empty());
}
