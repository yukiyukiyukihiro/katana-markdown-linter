use super::*;
use crate::rules::markdown::MarkdownRule;
use std::path::Path;

#[test]
fn spacing_helpers_handle_comments_and_front_matter() {
    let ctx = DocumentContext::new(Path::new("doc.md"), "---\ntitle: x\n---\n# H\n");
    assert!(is_blank(&ctx, 1, false));
    assert!(is_front_matter_line(&ctx, 1));
    assert!(!is_front_matter_line(&ctx, 3));
}

#[test]
fn oversized_edits_report_overflow_or_allocation_failure() {
    assert!(edit(0, "# A", 0, 0).unwrap().is_none());
    let valid = edit(0, "# A", 1, 2).unwrap().unwrap();
    assert_eq!(valid.replacement, "\n# A\n\n");
    let over = edit(0, "# A", usize::MAX, 0).err().unwrap().to_string();
    assert!(over.contains("too large"));
    let capacity = edit(0, "", isize::MAX as usize, 1)
        .err()
        .unwrap()
        .to_string();
    assert!(capacity.contains("MD022"));
}

#[test]
fn reads_default_and_rejects_invalid_spacing_values() {
    let rule = super::super::BlanksAroundHeadingsRule;
    assert!(rule.evaluate(Path::new("doc.md"), "# Heading\n").is_empty());
    let invalid = crate::RuleConfig {
        enabled: true,
        properties: [("lines_above".to_string(), "bogus".to_string())].into(),
    };
    let diagnostics = rule.evaluate_configured(Path::new("doc.md"), "# Heading\n", Some(&invalid));
    assert_eq!(diagnostics[0].rule_id, "config");
    let mut negative = invalid;
    negative
        .properties
        .insert("lines_below".into(), "-2".into());
    negative.properties.remove("lines_above");
    let diagnostics = rule.evaluate_configured(Path::new("doc.md"), "# H\n", Some(&negative));
    assert_eq!(diagnostics[0].rule_id, "config");
    assert!(diagnostics[0].message.contains("lines_below"));
}

#[test]
fn skips_front_matter_heading_when_not_included() {
    let ctx = DocumentContext::new(
        Path::new("doc.md"),
        "---\ntitle: x\n# comment\nother: y\n---\n# Heading\n",
    );
    assert!(super::super::BlanksAroundHeadingsRule
        .evaluate_context(&ctx, None)
        .is_empty());
}
