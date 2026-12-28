use super::*;

#[test]
fn reports_setext_heading_marker() {
    let diagnostics = HeadingStyleRule.evaluate(Path::new("test.md"), "Heading\n---\n");

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].rule_id, "MD003");
    assert_eq!(diagnostics[0].range.start_line, 1);
}

#[test]
fn fixes_setext_h1_to_atx_h1() {
    let diagnostics = HeadingStyleRule.evaluate(Path::new("test.md"), "Heading\n=======\n");

    let fix = diagnostics[0].fix_info.as_ref().expect("fix should exist");
    assert_eq!(fix.start_line, 1);
    assert_eq!(fix.start_column, 1);
    assert_eq!(fix.end_line, 3);
    assert_eq!(fix.end_column, 1);
    assert_eq!(fix.replacement, "# Heading\n");
}

#[test]
fn fixes_setext_h2_to_atx_h2() {
    let diagnostics = HeadingStyleRule.evaluate(Path::new("test.md"), "Heading\n-------\n");

    let fix = diagnostics[0].fix_info.as_ref().expect("fix should exist");
    assert_eq!(fix.replacement, "## Heading\n");
}

#[test]
fn fixes_setext_heading_preserving_crlf() {
    let diagnostics = HeadingStyleRule.evaluate(Path::new("test.md"), "Heading\r\n=======\r\n");

    let fix = diagnostics[0].fix_info.as_ref().expect("fix should exist");
    assert_eq!(fix.replacement, "# Heading\r\n");
}

#[test]
fn setext_heading_level_rejects_mixed_markers() {
    assert_eq!(setext_heading_level("=-="), None);
}

#[test]
fn ignores_standalone_horizontal_rule_after_blank_line() {
    let diagnostics = HeadingStyleRule.evaluate(Path::new("test.md"), "# Heading\n\n---\n\nText\n");

    assert!(diagnostics.is_empty());
}

#[test]
fn ignores_front_matter_delimiters() {
    let diagnostics =
        HeadingStyleRule.evaluate(Path::new("test.md"), "---\ntitle: Doc\n---\n\n# Doc\n");

    assert!(diagnostics.is_empty());
}

#[test]
fn setext_conversion_preserves_an_unterminated_last_line() {
    let diagnostics = HeadingStyleRule.evaluate(Path::new("test.md"), "Heading\n===");
    assert_eq!(
        diagnostics[0].fix_info.as_ref().unwrap().replacement,
        "# Heading"
    );
}
