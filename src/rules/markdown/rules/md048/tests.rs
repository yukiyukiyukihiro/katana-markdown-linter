use super::*;
use crate::{LintOptions, MarkdownLinter, RuleConfig};
use std::collections::HashMap;

fn md048_options(style: &str) -> LintOptions {
    let mut rules = HashMap::new();
    rules.insert(
        "MD048".to_string(),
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
fn fixes_mixed_fence_style_to_first_style_when_consistent() {
    let content = "```rust\ncode\n```\n\n~~~text\ncode\n~~~\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists");

    assert_eq!(md048.line, 5);
    assert!(md048.fix.is_some());
    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "```rust\ncode\n```\n\n```text\ncode\n```\n");
}

#[test]
fn fixes_configured_tilde_style() {
    let content = "```rust\ncode\n```\n";
    let results = MarkdownLinter::lint(content, &md048_options("tilde")).expect("lint runs");

    assert!(results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists")
        .fix
        .is_some());
    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "~~~rust\ncode\n~~~\n");
}

#[test]
fn fixes_configured_backtick_style() {
    let content = "~~~rust\ncode\n~~~\n";
    let results = MarkdownLinter::lint(content, &md048_options("backtick")).expect("lint runs");

    let fixed = MarkdownLinter::fix_with_results(content, &results);
    assert_eq!(fixed.content, "```rust\ncode\n```\n");
}

#[test]
fn keeps_diagnostic_but_skips_fix_when_target_marker_collides_inside_block() {
    let content = "```rust\ncode\n```\n\n~~~~\n```text\nnested\n```\n~~~~\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists");

    assert!(md048.fix.is_none());
}

#[test]
fn keeps_diagnostic_but_skips_fix_for_unclosed_fence() {
    let content = "```rust\ncode\n```\n\n~~~text\ncode\n";
    let results = MarkdownLinter::lint(content, &LintOptions::default()).expect("lint runs");
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .expect("MD048 diagnostic exists");

    assert!(md048.fix.is_none());
}

#[test]
fn handles_unknown_style_and_rejects_short_or_non_fence_markers() {
    let ctx = DocumentContext::new(std::path::Path::new("doc.md"), "```\ncode\n```");
    let config = md048_options("unknown");
    let style = config.rules.get("MD048").expect("rule config");
    assert_eq!(
        expected_fence_kind(&ctx, Some(style)),
        Some(FenceKind::Backtick)
    );
    assert_eq!(line_fence_kind("plain"), None);
    assert!(replace_fence_marker("~~", FenceKind::Backtick).is_none());
}

#[test]
fn skips_fix_for_a_single_line_fence() {
    let content = "```";
    let ctx = DocumentContext::new(Path::new("one.md"), content);
    let block = &ctx.code_blocks()[0];
    assert_eq!(block.start_line, block.end_line);
    assert_eq!(safe_fix(&ctx, block, FenceKind::Tilde), None);
    let results = MarkdownLinter::lint(content, &md048_options("tilde")).unwrap();
    let md048 = results
        .iter()
        .find(|result| result.rule_id == "MD048")
        .unwrap();
    assert!(md048.fix.is_none());
}
