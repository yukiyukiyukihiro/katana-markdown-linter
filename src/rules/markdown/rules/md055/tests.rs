use super::*;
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

#[test]
fn supports_leading_only_style_and_skips_unsafe_fix() {
    let content = "| A | B |\n|---|---|\n| `x` | y |\n";
    let results = MarkdownLinter::lint(content, &md055_options("leading_only")).expect("lint runs");
    assert!(results.iter().any(|result| result.rule_id == "MD055"));
    let ctx = DocumentContext::new(std::path::Path::new("doc.md"), content);
    let table = &ctx.tables()[0];
    assert!(safe_fix(&ctx, table, PipeStyle::LeadingOnly).is_none());
    assert_eq!(
        format_row(&table.rows[0], PipeStyle::LeadingOnly),
        "| A | B"
    );
    assert_eq!(
        format_row(&table.rows[0], PipeStyle::LeadingAndTrailing),
        "| A | B |"
    );
    assert_eq!(
        format_row(&table.rows[0], PipeStyle::TrailingOnly),
        "A | B |"
    );
    assert_eq!(
        format_row(&table.rows[0], PipeStyle::NoLeadingOrTrailing),
        "A | B"
    );
}

#[test]
fn skips_fix_when_removing_a_pipe_would_remove_an_empty_cell() {
    let content = "| A | B |\n|---|---|\n|   | x |\n";
    let ctx = DocumentContext::new(std::path::Path::new("doc.md"), content);
    let table = &ctx.tables()[0];

    assert!(table.rows.iter().all(|row| row.safe_to_fix));
    assert_eq!(table.rows[2].cells[0].text, "");
    assert!(safe_fix(&ctx, table, PipeStyle::NoLeadingOrTrailing).is_none());
}

#[test]
fn configured_styles_match_the_corresponding_pipe_positions() {
    for (setting, header, expected) in [
        (
            "leading_and_trailing",
            "| A | B |",
            PipeStyle::LeadingAndTrailing,
        ),
        ("leading_only", "| A | B", PipeStyle::LeadingOnly),
        (
            "no_leading_or_trailing",
            "A | B",
            PipeStyle::NoLeadingOrTrailing,
        ),
        ("trailing_only", "A | B |", PipeStyle::TrailingOnly),
    ] {
        let source = format!("{header}\n| --- | --- |\n");
        let ctx = DocumentContext::new(std::path::Path::new("x.md"), &source);
        assert_eq!(row_style(&ctx.tables()[0].rows[0]), expected);
        let options = md055_options(setting);
        assert_eq!(
            configured_pipe_style(options.rules.get("MD055")),
            Some(expected)
        );
    }
    assert_eq!(
        configured_pipe_style(md055_options("unknown").rules.get("MD055")),
        None
    );
}
