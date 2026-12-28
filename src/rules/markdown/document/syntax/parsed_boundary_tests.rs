use super::*;

#[test]
fn record_link_handles_collapsed_and_unknown_types() {
    let mut syntax = ParsedSyntax::default();
    let text = "[a][b] [c][]";
    syntax.record_link(
        SourceRange { start: 0, end: 6 },
        pulldown_cmark::LinkType::ShortcutUnknown,
        text,
    );
    syntax.record_link(
        SourceRange { start: 7, end: 10 },
        pulldown_cmark::LinkType::Collapsed,
        text,
    );
    assert_eq!(syntax.links.len(), 1);
    assert_eq!(syntax.links[0].range, SourceRange { start: 7, end: 12 });
}

#[test]
fn collecting_link_kinds_preserves_email_and_shortcut_styles() {
    let content = "<a@b.org> [x]\n\n[x]: /url\n";
    let links = ParsedSyntax::body_links(content, 0);
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].style, LinkStyle::Email);
    assert_eq!(links[1].style, LinkStyle::Shortcut);
}
