use katana_markdown_linter::{LintOptions, MarkdownLinter, RuleConfig};
use std::collections::HashMap;

fn options(rule: &str, style: &str) -> LintOptions {
    LintOptions {
        rules: HashMap::from([(
            rule.to_owned(),
            RuleConfig {
                enabled: true,
                properties: HashMap::from([("style".into(), style.into())]),
            },
        )]),
        ..LintOptions::default()
    }
}

#[test]
fn exercises_code_fence_and_table_style_edges() {
    let indented =
        MarkdownLinter::lint("    code\n\n```rust\nx\n```\n", &LintOptions::default()).unwrap();
    assert!(indented.iter().any(|d| d.rule_id == "MD046"));
    let fence = MarkdownLinter::lint("~~~rust\nx\n~~~\n", &options("MD048", "backtick")).unwrap();
    assert!(fence.iter().any(|d| d.rule_id == "MD048"));
    let table = MarkdownLinter::lint(
        "A | B\n---|---\n1 | 2 | 3\n",
        &options("MD055", "trailing_only"),
    )
    .unwrap();
    assert!(table.iter().any(|d| d.rule_id == "MD055"));
    let count =
        MarkdownLinter::lint("| A | B |\n|---|---|\n| 1 |\n", &LintOptions::default()).unwrap();
    assert!(count.iter().any(|d| d.rule_id == "MD056"));
}

#[test]
fn exercises_reference_and_link_style_edges() {
    let options = LintOptions {
        rules: HashMap::from([
            (
                "MD052".into(),
                RuleConfig {
                    enabled: true,
                    properties: HashMap::from([("shortcut_syntax".into(), "true".into())]),
                },
            ),
            (
                "MD054".into(),
                RuleConfig {
                    enabled: true,
                    properties: HashMap::from([("inline".into(), "false".into())]),
                },
            ),
        ]),
        ..LintOptions::default()
    };
    let results =
        MarkdownLinter::lint("[missing]\n\n[text](https://example.com)\n", &options).unwrap();
    assert!(results.iter().any(|d| d.rule_id == "MD052"));
    assert!(results.iter().any(|d| d.rule_id == "MD054"));
}
