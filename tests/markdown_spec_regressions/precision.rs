use super::context;
use katana_markdown_linter::{LintOptions, MarkdownLinter, RuleCatalogService, RuleConfig};

pub(super) fn options(ids: &[&str], settings: &[(&str, &str)]) -> LintOptions {
    let mut options = LintOptions::default();
    for rule in RuleCatalogService::implemented_rules() {
        let enabled = ids.contains(&rule.id.as_str());
        options.rules.insert(
            rule.id,
            RuleConfig {
                enabled,
                properties: settings
                    .iter()
                    .filter(|_| enabled)
                    .map(|&(k, v)| (k.into(), v.into()))
                    .collect(),
            },
        );
    }
    options
}

pub(super) fn assert_stable(input: &str, expected: &str, options: &LintOptions) {
    let fixed = MarkdownLinter::fix(input, options).unwrap();
    assert_eq!(fixed.content, expected);
    let repeated = MarkdownLinter::fix(&fixed.content, options).unwrap();
    assert_eq!(repeated.content, expected);
    assert_eq!(repeated.applied_fixes, 0);
}

#[test]
fn indented_examples_are_literal_but_hanging_paragraphs_are_not() {
    let input = "    [ code ](u) https://example.org\n\n\t[ tab ](v)\n\nText\n    [ link ](t)\n";
    let ctx = context(input);
    assert!(ctx.is_code_line(0) && ctx.is_code_line(2));
    assert!(!ctx.is_code_line(5));
    assert_eq!(ctx.inline_links().len(), 1);
    let options = options(&["MD034", "MD039"], &[]);
    assert_stable(input, &input.replace("[ link ]", "[link]"), &options);
}

#[test]
fn md046_does_not_turn_paragraphs_or_html_into_code() {
    let input = "```txt\nok\n```\n\nText\n    continuation\n\n<pre>\n    literal\n</pre>\n";
    let options = options(&["MD046"], &[]);
    assert!(MarkdownLinter::lint(input, &options).unwrap().is_empty());
    assert_stable(input, input, &options);
}

#[test]
fn md046_preserves_internal_blank_lines_and_literal_fences() {
    let input = "```txt\r\nok\r\n```\r\n\r\n    a\r\n\r\n    ```\r\n    b\r\n";
    let expected = "```txt\r\nok\r\n```\r\n\r\n````\r\na\r\n\r\n```\r\nb\r\n````\r\n";
    assert_stable(input, expected, &options(&["MD046"], &[]));
}

#[test]
fn md048_skips_invalid_info_strings_and_false_closers() {
    let options = options(&["MD048"], &[("style", "backtick")]);
    for input in [
        "~~~a`b\ncode\n~~~\n",
        "~~~~\ncode\n~~~\n",
        "~~~\na\n~~~suffix\n",
        "~~~\na\n    ~~~\n",
    ] {
        let diagnostics = MarkdownLinter::lint(input, &options).unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].fix.is_none(), "{input:?}");
        assert_stable(input, input, &options);
    }
}

#[test]
fn md048_edits_only_markers() {
    let input = "  ~~~text\r\n  日本語\n  value\r\n  ~~~~\t\r\n";
    let expected = "  ```text\r\n  日本語\n  value\r\n  ````\t\r\n";
    assert_stable(
        input,
        expected,
        &options(&["MD048"], &[("style", "backtick")]),
    );
}

#[test]
fn md054_keeps_image_marker_first_definition_angle_destination_and_title() {
    let input = "[a](u) ![Ref][]\n\n[ref]: <a\\>b) c> \"Title\"\n[REF]: wrong\n";
    let ctx = context(input);
    assert_eq!(ctx.reference_definitions()[0].destination, "a\\>b) c");
    let expected = input.replace("![Ref][]", "![Ref](<a\\>b) c> \"Title\")");
    assert_stable(
        input,
        &expected,
        &options(&["MD054"], &[("collapsed", "false")]),
    );
}

#[test]
fn table_ends_before_new_blocks_even_with_pipes() {
    for next in ["# Section | two", "> x | y", "- x | y", "1. x | y"] {
        let input = format!("| A | B |\n|---|---|\n{next}\n");
        let ctx = context(&input);
        assert_eq!(ctx.tables()[0].end_line, 1, "{next}");
        assert_stable(&input, &input, &options(&["MD055", "MD056"], &[]));
    }
}

#[test]
fn gfm_short_body_row_without_pipes_is_still_a_row() {
    let input = "| A | B |\n|---|---|\nshort\n| x | y |\n";
    let ctx = context(input);
    assert_eq!(ctx.tables()[0].rows.len(), 4);
    let options = options(&["MD055", "MD056", "MD058"], &[]);
    let diagnostics = MarkdownLinter::lint(input, &options).unwrap();
    assert!(diagnostics
        .iter()
        .any(|d| d.rule_id == "MD056" && d.line == 3));
    assert!(!diagnostics.iter().any(|d| d.rule_id == "MD058"));
    assert_stable(
        input,
        "| A | B |\n| --- | --- |\n| short |  |\n| x | y |\n",
        &options,
    );
}

#[test]
fn table_style_preserves_literal_dashes_and_line_endings() {
    let input = "|A|B|\r\n|-|-|\r\n|-|--|\n";
    let expected = "| A | B |\r\n| --- | --- |\r\n| - | -- |\n";
    assert_stable(
        input,
        expected,
        &options(&["MD060"], &[("style", "compact")]),
    );
}

#[test]
fn removing_a_required_pipe_must_not_destroy_a_table_or_drop_an_empty_cell() {
    let options = options(&["MD055"], &[("style", "no_leading_or_trailing")]);
    for input in ["| A |\n|---|\n| x |\n", "| A | B |\n|---|---|\n| x |  |\n"] {
        let diagnostics = MarkdownLinter::lint(input, &options).unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].fix.is_none());
        assert_stable(input, input, &options);
    }
}

#[test]
fn commonmark_237_implicit_fence_end_does_not_extend_the_quote() {
    let input = "> ```\nfoo\n```\n";
    let expected = "> ```text\n\nfoo\n\n```text\n";
    assert_stable(input, expected, &LintOptions::default());
}

#[test]
fn blank_lines_retain_shared_quote_depth_and_local_crlf() {
    let input = "> > intro\r\n> > ~~~text\r\n> > x\r\n> > ~~~\r\n> > next\r\n";
    let expected = "> > intro\r\n> >\r\n> > ~~~text\r\n> > x\r\n> > ~~~\r\n> >\r\n> > next\r\n";
    assert_stable(input, expected, &options(&["MD031"], &[]));
    let table = "| a | b |\r\n|---|---|\r\n# Title | text\r\n";
    let blank = table.replace("# Title", "\r\n# Title");
    assert_stable(table, &blank, &options(&["MD058"], &[]));
}

#[test]
fn md046_respects_explicit_style_and_the_first_block_for_consistency() {
    let input = "    code\n\n~~~rust\nsource\n~~~\n";
    for style in ["indented", "consistent"] {
        let opts = options(&["MD046"], &[("style", style)]);
        let diagnostics = MarkdownLinter::lint(input, &opts).unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].line, 3);
        assert!(diagnostics[0].fix.is_none());
        assert_stable(input, input, &opts);
    }
    let opts = options(&["MD046"], &[("style", "fenced")]);
    assert_stable("    code\n", "```\ncode\n```\n", &opts);
}

#[test]
fn table_padding_preserves_indents_and_internal_spacing_in_list_items() {
    let input = "- notes\n\n  | A | B | C |\n  |---|---|---|\n  | x   | y |\n";
    let expected = input.replace("| x   | y |", "| x   | y |  |");
    assert_stable(input, &expected, &options(&["MD056"], &[]));
}
