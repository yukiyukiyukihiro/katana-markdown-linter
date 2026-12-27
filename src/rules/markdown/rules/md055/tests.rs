use crate::{LintOptions, MarkdownLinter, RuleConfig};
use std::collections::HashMap;

fn md055_options(style: &str) -> LintOptions {
    let mut rules = HashMap::new();
    rules.insert(
        "MD055".to_string(),
        RuleConfig {
            enabled: true,
            properties: HashMap::from([("style".to_string(), style.to_string())]),
        },
    );
    LintOptions {
        rules,
        ..LintOptions::default()
    }
}

#[test]
fn fixes_table_pipe_style_to_leading_and_trailing() {
    let content = "| A | B |\n|---|---\n  C | D\n";
    let results =
        MarkdownLinter::lint(content, &md055_options("leading_and_trailing")).expect("lint runs");
    let md055 = results
        .iter()
        .find(|result| result.rule_id == "MD055")
        .expect("MD055 diagnostic exists");

    assert!(md055.fix.is_some());
    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "| A | B |\n| --- | --- |\n| C | D |\n");
}

#[test]
fn ignores_pipe_text_inside_code_fences() {
    let content = "```md\nA | B\n---|---\n```\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");

    assert!(results.iter().all(|result| result.rule_id != "MD055"));
}

#[test]
fn ignores_html_links_and_mermaid_pipes_that_are_not_tables() {
    let content = concat!(
        "<p align=\"center\">\n",
        "  <a href=\"sample_diagrams.md\">English</a> | 日本語\n",
        "</p>\n\n",
        "```mermaid\n",
        "graph TD\n",
        "    B -->|Yes| C[処理A]\n",
        "    B -->|No| D[処理B]\n",
        "```\n"
    );
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");

    assert!(results.iter().all(|result| result.rule_id != "MD055"));
}
