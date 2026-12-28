use katana_markdown_linter::{LintOptions, MarkdownLinter, RuleCatalogService, RuleConfig};
use std::collections::HashMap;

fn md060_options(style: &str, aligned_delimiter: bool) -> LintOptions {
    let mut options = LintOptions::default();
    for rule in RuleCatalogService::implemented_rules() {
        options.rules.insert(
            rule.id.to_string(),
            RuleConfig {
                enabled: false,
                properties: HashMap::new(),
            },
        );
    }
    options.rules.insert(
        "MD060".to_string(),
        RuleConfig {
            enabled: true,
            properties: HashMap::from([
                ("style".into(), style.into()),
                ("aligned_delimiter".into(), aligned_delimiter.to_string()),
            ]),
        },
    );
    options
}

#[test]
fn md060_aligned_ignores_escaped_pipes_in_cell_content() {
    let content = "| A    | B |\n| ---- | - |\n| x\\|y | z |\n";

    let diagnostics =
        MarkdownLinter::lint(content, &md060_options("aligned", false)).expect("lint should run");

    assert!(
        diagnostics.is_empty(),
        "unexpected diagnostics: {diagnostics:?}"
    );
}

#[test]
fn align_delimiter_to_the_header_in_one_fix() {
    let input = "| Hello | B |\r\n| --- | --- |\r\n| x | z |\r\n";
    for style in ["compact", "tight", "aligned", "any"] {
        let opts = md060_options(style, true);
        let result = MarkdownLinter::fix(input, &opts).unwrap();
        assert_eq!(result.applied_fixes, 1, "{style}");
        assert!(
            MarkdownLinter::lint(&result.content, &opts)
                .unwrap()
                .is_empty(),
            "{style}"
        );
        assert_eq!(result.content.matches("\r\n").count(), 3);
        assert_eq!(
            MarkdownLinter::fix(&result.content, &opts)
                .unwrap()
                .applied_fixes,
            0
        );
    }
}

#[test]
fn preserve_unicode_column_width_and_colons_when_aligning() {
    let input = "| 項目 | 値 |\n| :--: | ---: |\n| x | z |\n";
    let expected = "| 項目 | 値 |\n| :--: | -: |\n| x | z |\n";
    let opts = md060_options("compact", true);
    assert_eq!(MarkdownLinter::fix(input, &opts).unwrap().content, expected);
    assert!(MarkdownLinter::lint(expected, &opts).unwrap().is_empty());
    let opts = md060_options("aligned", true);
    let fixed = MarkdownLinter::fix(input, &opts).unwrap();
    assert_eq!(fixed.applied_fixes, 1);
    assert!(MarkdownLinter::lint(&fixed.content, &opts)
        .unwrap()
        .is_empty());
}

#[test]
fn incompatible_alignment_cannot_offer_an_ineffective_fix() {
    let input = "| A | B |\n| :---: | --- |\n| x | z |\n";
    let opts = md060_options("compact", true);
    let issues = MarkdownLinter::lint(input, &opts).unwrap();
    assert_eq!(issues.len(), 1);
    assert!(issues[0].fix.is_none());
    assert_eq!(MarkdownLinter::fix(input, &opts).unwrap().applied_fixes, 0);
}
