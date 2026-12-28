use super::*;

#[test]
fn malformed_markdown_link_advances_past_unclosed_bracket() {
    let ctx =
        crate::rules::markdown::DocumentContext::new(std::path::Path::new("doc.md"), "[broken");
    assert!(markdown_links_on_line(&ctx, 0, &ctx.lines()[0], &[]).is_empty());
}

#[test]
fn unresolved_brackets_do_not_hide_the_following_inline_link() {
    let ctx = DocumentContext::new(std::path::Path::new("doc.md"), "[broken][good](/url)");
    let links = markdown_links_on_line(&ctx, 0, &ctx.lines()[0], &[]);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].text, Some("good"));
    assert_eq!(links[0].destination, Some("/url"));
}
