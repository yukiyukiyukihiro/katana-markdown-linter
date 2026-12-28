use katana_markdown_linter::rules::markdown::*;
use katana_markdown_linter::RuleConfig;
use std::collections::HashMap;
use std::path::Path;

fn run<R: MarkdownRule>(rule: R, text: &str) {
    let _ = rule.evaluate(Path::new("coverage.md"), text);
}

fn assert_violation<R: MarkdownRule>(rule: R, text: &str, id: &str) {
    let diagnostics = rule.evaluate(Path::new("coverage.md"), text);
    assert!(!diagnostics.is_empty(), "{id} should report a violation");
    assert!(diagnostics
        .iter()
        .all(|diagnostic| diagnostic.rule_id == id));
}

#[test]
fn exercises_rule_edge_inputs() {
    assert_violation(NoBlanksBlockquoteRule, "> quote\n\n> more\n", "MD028");
    run(
        NoBlanksBlockquoteRule,
        "> [!NOTE]\n> one\n\n> [!TIP]\n> two\n",
    );
    assert_violation(HeadingStartLeftRule, "  # indented\n", "MD023");
    assert_violation(BlanksAroundHeadingsRule, "text\n# heading\ntext\n", "MD022");
    run(HeadingStyleRule, "# heading ##\n");
    assert_violation(BlanksAroundListsRule, "text\n- item\n", "MD032");
    assert_violation(
        ListIndentRule,
        "- one\n  - nested\n   - inconsistent\n",
        "MD005",
    );
    assert_violation(UlStyleRule, "- one\n* two\n", "MD004");
    assert_violation(OlPrefixRule, "1. one\n3. three\n", "MD029");
    assert_violation(ListMarkerSpaceRule, "-  item\n1.  item\n", "MD030");
    assert_violation(UnorderedListIndentRule, "- parent\n    * child\n", "MD007");
    assert_violation(FencedCodeLanguageRule, "```\ncode\n```\n", "MD040");
    assert_violation(LineLengthRule, &format!("{} x\n", "a".repeat(80)), "MD013");
    assert_violation(
        NoBareUrlsRule,
        "https://example.com, and <https://example.org>\n",
        "MD034",
    );
    assert_violation(
        NoSpacesInLinksRule,
        "[ text ](url)\n![ text ](url)\n",
        "MD039",
    );
    run(RequiredHeadingsRule, "# Actual\n");
    run(CodeBlockStyleRule, "    indented\n");
    run(CodeFenceStyleRule, "~~~\ncode\n~~~\n```\ncode\n```\n");
    assert_violation(NoEmphasisAsHeadingRule, "\n**Title**\n\n", "MD036");
    assert_violation(HrStyleRule, "---\n***\n", "MD035");
    assert_violation(SingleTrailingNewlineRule, "no newline", "MD047");
    assert_violation(SpacesInEmphasisRule, "* spaced *\n", "MD037");
}

#[test]
fn builds_and_evaluates_every_registered_user_rule() {
    let text = "# Title\n\ntext https://example.com\n\n- item\n\n```\ncode\n```\n";
    for rule in MarkdownLinterOps::get_user_configurable_rules() {
        let _ = rule.evaluate(Path::new("coverage.md"), text);
    }
}

#[test]
fn exercises_configured_rule_paths() {
    let path = Path::new("coverage.md");
    let config = |pairs: &[(&str, &str)]| RuleConfig {
        enabled: true,
        properties: pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect::<HashMap<_, _>>(),
    };
    let _ = RequiredHeadingsRule.evaluate_configured(
        path,
        "# Title\n## Detail\n",
        Some(&config(&[("headings", "[\"*\", \"# title\"]")])),
    );
    let _ = CodeBlockStyleRule.evaluate_configured(
        path,
        "    code\n",
        Some(&config(&[("style", "indented")])),
    );
    let _ = CodeFenceStyleRule.evaluate_configured(
        path,
        "~~~\ncode\n~~~\n",
        Some(&config(&[("style", "backtick")])),
    );
    let _ =
        HrStyleRule.evaluate_configured(path, "---\n***\n", Some(&config(&[("style", "- - -")])));
}
