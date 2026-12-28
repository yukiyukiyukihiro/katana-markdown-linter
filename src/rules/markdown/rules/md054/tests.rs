use super::*;
use crate::RuleConfig;
use std::path::Path;

#[test]
fn fixes_collapsed_reference_to_inline_when_definition_exists() {
    let rule = LinkStyleRule;
    let config = RuleConfig {
        enabled: true,
        properties: [("collapsed".to_string(), "false".to_string())]
            .into_iter()
            .collect(),
    };
    let diagnostics = rule.evaluate_configured(
        Path::new("doc.md"),
        "[inline](target)\n[ref][]\n\n[ref]: https://example.com\n",
        Some(&config),
    );

    assert_eq!(diagnostics.len(), 1);
    let fix = diagnostics[0]
        .fix_info
        .as_ref()
        .expect("collapsed reference should be fixable");
    assert_eq!(fix.replacement, "[ref](https://example.com)");
}

#[test]
fn default_config_allows_collapsed_references() {
    let rule = LinkStyleRule;
    let diagnostics = rule.evaluate(
        Path::new("doc.md"),
        "[inline](target)\n[ref][]\n\n[ref]: https://example.com\n",
    );

    assert!(diagnostics.is_empty());
}
