use super::precision::{assert_stable, options};
use katana_markdown_linter::MarkdownLinter;

#[test]
fn shortcut_after_nested_image_ignores_the_outer_link_title() {
    let input = "[![alt](/img)](/url \"[missing]\") [real]\n";
    let opts = options(&["MD052"], &[("shortcut_syntax", "true")]);
    let issues = MarkdownLinter::lint(input, &opts).unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].column, input.find("[real]").unwrap() + 1);
}

#[test]
fn metadata_does_not_shadow_or_delete_a_body_definition() {
    let meta = "---\r\n[id]: /metadata\r\nname: '[ignored][missing]'\r\n---\r\n";
    let input = format!("{meta}\r\n[id]: /real\r\n\r\n[id][]\r\n");
    let check = options(&["MD052", "MD053"], &[]);
    assert!(MarkdownLinter::lint(&input, &check).unwrap().is_empty());
    assert_stable(&input, &input, &check);
    let style = options(&["MD054"], &[("collapsed", "false")]);
    assert_stable(&input, &input.replace("[id][]", "[id](/real)"), &style);
    let missing = format!("{meta}\r\n[id][]\r\n");
    let problems = MarkdownLinter::lint(&missing, &check).unwrap();
    assert_eq!(problems.len(), 1);
    assert_eq!((problems[0].line, problems[0].column), (6, 1));
    assert!(MarkdownLinter::lint(&missing, &style).unwrap().is_empty());
}

#[test]
fn metadata_does_not_trigger_shortcut_or_link_style_diagnostics() {
    let source = "---\ntags: [one]\nsite: <https://a.example>\n---\n\n[real]\n";
    let shortcut = options(&["MD052"], &[("shortcut_syntax", "true")]);
    let issues = MarkdownLinter::lint(source, &shortcut).unwrap();
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].line, 6);
    let style = options(&["MD054"], &[("autolink", "false")]);
    assert!(MarkdownLinter::lint(source, &style).unwrap().is_empty());
}

#[test]
fn full_and_shortcut_references_keep_label_image_title_and_line_endings() {
    let opts = options(&["MD054"], &[("shortcut", "false"), ("full", "false")]);
    let input = "![説明][logo] [go]\r\n\r\n[logo]: <a b.png> \"caption\"\r\n[go]: /home\r\n";
    let expected = input
        .replace("][logo]", "](<a b.png> \"caption\")")
        .replace("[go]\r", "[go](/home)\r");
    assert_stable(input, &expected, &opts);
}

#[test]
fn disabled_inline_links_cannot_lose_a_distinct_label_title_or_image() {
    let opts = options(&["MD054"], &[("inline", "false")]);
    let source =
        "[text](https://a.org) ![alt](https://a.org) [https://a.org](https://a.org \"T\")\n";
    let issues = MarkdownLinter::lint(source, &opts).unwrap();
    assert_eq!(issues.len(), 3);
    assert!(issues.iter().all(|issue| issue.fix.is_none()));
    assert_stable(source, source, &opts);
}

#[test]
fn autolinks_preserve_mailto_and_skip_ambiguous_expansions() {
    let opts = options(&["MD054"], &[("autolink", "false")]);
    assert_stable(
        "See <a@example.org>\n",
        "See [a@example.org](mailto:a@example.org)\n",
        &opts,
    );
    for source in [
        "!<https://a.org>\n",
        "<https://a.org/?x=1&amp;y=2>\n",
        "<https://a.org/_foo_/bar>\n",
    ] {
        let issues = MarkdownLinter::lint(source, &opts).unwrap();
        assert_eq!(issues.len(), 1);
        assert!(issues[0].fix.is_none(), "{source}");
        assert_stable(source, source, &opts);
    }
}

#[test]
fn repeated_url_diagnostics_are_independent_of_lossless_conversion() {
    let opts = options(&["MD054"], &[("url_inline", "false")]);
    let plain = "https://example.org/foo_bar_baz";
    let input = format!("[{plain}]({plain})\n");
    assert_stable(&input, &format!("<{plain}>\n"), &opts);
    for url in ["https://example.org/_bar_/", "https://example.org/?q=&amp;"] {
        let input = format!("[{url}]({url})\n");
        let issues = MarkdownLinter::lint(&input, &opts).unwrap();
        assert_eq!(issues.len(), 1, "{url}");
        assert!(issues[0].fix.is_none(), "{url}");
        assert_stable(&input, &input, &opts);
    }
}

#[test]
fn conflicting_style_preferences_do_not_propose_a_forbidden_target() {
    let opts = options(
        &["MD054"],
        &[
            ("autolink", "false"),
            ("inline", "false"),
            ("full", "false"),
        ],
    );
    let input = "[go][id] <https://a.org>\n\n[id]: https://a.org\n";
    let issues = MarkdownLinter::lint(input, &opts).unwrap();
    assert_eq!(issues.len(), 2);
    assert!(issues.iter().all(|issue| issue.fix.is_none()));
    assert_stable(input, input, &opts);
}
