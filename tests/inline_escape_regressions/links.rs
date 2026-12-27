use super::*;

#[test]
fn escaped_link_openers_respect_backslash_parity() {
    let escaped = context(r"\[ text ](target)");
    assert!(escaped.inline_links().is_empty());

    let active = context(r"\\[ text ](target)");
    assert_eq!(active.inline_links().len(), 1);
    assert_eq!(active.inline_links()[0].text, Some(" text "));
}

#[test]
fn escaped_exclamation_is_not_an_image_link() {
    let ctx = context(r"\![ text ](target)");
    assert_eq!(ctx.inline_links().len(), 1);
    assert!(!ctx.inline_links()[0].kind.is_image());
    let range = ctx.inline_links()[0].full_range;
    assert_eq!(&ctx.content()[range.start..range.end], "[ text ](target)");
}

#[test]
fn brackets_inside_code_spans_do_not_close_link_text() {
    let ctx = context("[a `]` b](target)");
    assert_eq!(ctx.inline_links().len(), 1);
    assert_eq!(ctx.inline_links()[0].text, Some("a `]` b"));
}

#[test]
fn md039_does_not_fix_escaped_link_like_text() {
    let source = r"\[ text ](target)";
    let diagnostics = NoSpacesInLinksRule.evaluate(Path::new("inline-escape.md"), source);
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn angle_destinations_keep_parentheses_and_escaped_closing_angles() {
    let source = "[x](<foo)bar>) [y](<foo\\>bar>)";
    let ctx = context(source);
    assert_eq!(ctx.inline_links().len(), 2);
    assert_eq!(ctx.inline_links()[0].destination, Some("foo)bar"));
    assert_eq!(ctx.inline_links()[1].destination, Some("foo\\>bar"));
    for link in ctx.inline_links() {
        let range = link.destination_range.unwrap();
        assert_eq!(Some(&source[range.start..range.end]), link.destination);
        assert!(source[link.full_range.start..link.full_range.end].ends_with(">)"));
    }
}

#[test]
fn trimming_link_text_must_not_escape_the_closing_bracket() {
    let path = Path::new("inline-escape.md");
    let odd = NoSpacesInLinksRule.evaluate(path, r"[ label\ ](url)");
    assert_eq!(odd.len(), 1);
    assert!(odd[0].fix_info.is_none());
    let even = NoSpacesInLinksRule.evaluate(path, r"[ label\\ ](url)");
    assert_eq!(even[0].fix_info.as_ref().unwrap().replacement, r"label\\");
}

#[test]
fn collapsed_links_respect_inline_policy_and_do_not_lose_multiline_titles() {
    use katana_markdown_linter::rules::markdown::LinkStyleRule;
    let config = |inline: &str| RuleConfig {
        enabled: true,
        properties: HashMap::from([
            ("collapsed".into(), "false".into()),
            ("inline".into(), inline.into()),
        ]),
    };
    let source = "[a][]\n\n[a]: <url>\n";
    let rule = LinkStyleRule;
    let diagnostics = rule.evaluate_context(&context(source), Some(&config("true")));
    assert_eq!(
        diagnostics[0].fix_info.as_ref().unwrap().replacement,
        "[a](<url>)"
    );
    let disabled = rule.evaluate_context(&context(source), Some(&config("false")));
    assert!(disabled[0].fix_info.is_none());
    let title = context("[a][]\n\n[a]: <url>\n  \"title\"\n");
    let ambiguous = rule.evaluate_context(&title, Some(&config("true")));
    assert!(ambiguous[0].fix_info.is_none());
}
