use super::*;
use crate::RuleConfig;
use std::path::Path;

#[test]
fn reports_extra_space_after_list_marker() {
    assert!(list_marker("1.no space").is_none());
    let diagnostics = ListMarkerSpaceRule.evaluate(Path::new("doc.md"), "-  item\n1.  item");
    assert_eq!(diagnostics.len(), 2);
    assert!(diagnostics
        .iter()
        .all(|diagnostic| diagnostic.fix_info.is_some()));
}

#[test]
fn fixes_to_configured_single_line_spacing() {
    let config = RuleConfig {
        enabled: true,
        properties: [("ul_single".to_string(), "2".to_string())].into(),
    };
    let diagnostics =
        ListMarkerSpaceRule.evaluate_configured(Path::new("doc.md"), "- item", Some(&config));
    assert_eq!(diagnostics[0].fix_info.as_ref().unwrap().replacement, "  ");
}

#[test]
fn ignores_non_list_lines_and_uses_multiline_spacing() {
    assert!(ListMarkerSpaceRule
        .evaluate(Path::new("doc.md"), "text\n")
        .is_empty());
    let config = RuleConfig {
        enabled: true,
        properties: [("ul_multi".to_string(), "2".to_string())].into(),
    };
    let diagnostics = ListMarkerSpaceRule.evaluate_configured(
        Path::new("doc.md"),
        "- item\n  continuation\n",
        Some(&config),
    );
    assert_eq!(diagnostics[0].fix_info.as_ref().unwrap().replacement, "  ");
}

#[test]
fn uses_ordered_multiline_spacing_and_handles_end_of_document() {
    let config = RuleConfig {
        enabled: true,
        properties: [("ol_multi".to_string(), "2".to_string())].into(),
    };
    let diagnostics = ListMarkerSpaceRule.evaluate_configured(
        Path::new("doc.md"),
        "1. item\n    continuation\n",
        Some(&config),
    );
    assert_eq!(diagnostics[0].fix_info.as_ref().unwrap().replacement, "  ");
    let ctx = DocumentContext::new(Path::new("doc.md"), "- item");
    assert!(!is_multiline(&ctx, 1));
}
