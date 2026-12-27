use katana_markdown_linter::rules::markdown::{
    MarkdownRule, NoMissingSpaceAtxRule, NoMissingSpaceClosedAtxRule, NoMultipleSpaceAtxRule,
    NoMultipleSpaceClosedAtxRule,
};
use std::path::Path;

fn no_diagnostics<R: MarkdownRule>(rule: R, source: &str) {
    assert!(rule.evaluate(Path::new("spec.md"), source).is_empty());
}

#[test]
fn atx_spacing_rules_ignore_more_than_six_hashes() {
    no_diagnostics(NoMissingSpaceAtxRule, "#######Heading\n");
    no_diagnostics(NoMultipleSpaceAtxRule, "#######  Heading\n");
}

#[test]
fn atx_spacing_rules_ignore_indented_code() {
    no_diagnostics(NoMissingSpaceAtxRule, "    #Heading\n");
    no_diagnostics(NoMultipleSpaceAtxRule, "    #  Heading\n");
}

#[test]
fn atx_spacing_rules_ignore_raw_html_content() {
    let source = "<div>\n#Heading\n#  Heading\n</div>\n";
    no_diagnostics(NoMissingSpaceAtxRule, source);
    no_diagnostics(NoMultipleSpaceAtxRule, source);
}

#[test]
fn closed_atx_rules_keep_existing_valid_and_invalid_forms() {
    assert_eq!(
        NoMissingSpaceClosedAtxRule
            .evaluate(Path::new("spec.md"), "#Heading#\n## Heading##\n")
            .len(),
        2
    );
    assert_eq!(
        NoMultipleSpaceClosedAtxRule
            .evaluate(Path::new("spec.md"), "# Heading #\n")
            .len(),
        0
    );
}

#[test]
fn closed_atx_rules_ignore_html_indented_and_escaped_hashes() {
    let html = "<div>\n#Heading#\n#  Heading  #\n</div>\n";
    no_diagnostics(NoMissingSpaceClosedAtxRule, html);
    no_diagnostics(NoMultipleSpaceClosedAtxRule, html);
    no_diagnostics(NoMissingSpaceClosedAtxRule, "    #Heading#\n");
    no_diagnostics(NoMultipleSpaceClosedAtxRule, "    #  Heading  #\n");
    no_diagnostics(NoMissingSpaceClosedAtxRule, "# Heading \\#\n");
    no_diagnostics(NoMultipleSpaceClosedAtxRule, "#  Heading \\#\n");
}

#[test]
fn closed_atx_rules_accept_tab_as_heading_separator() {
    no_diagnostics(NoMissingSpaceClosedAtxRule, "#\tHeading\t#\n");
    no_diagnostics(NoMultipleSpaceClosedAtxRule, "#\tHeading\t#\n");
}

#[test]
fn multiple_space_atx_fix_consumes_the_whole_space_run() {
    let diagnostics = NoMultipleSpaceAtxRule.evaluate(Path::new("spec.md"), "#   Heading\n");
    let fix = diagnostics[0].fix_info.as_ref().expect("fix exists");
    assert_eq!(fix.replacement, " ");
    assert_eq!(fix.start_column, 2);
    assert_eq!(fix.end_column, 5);
}
