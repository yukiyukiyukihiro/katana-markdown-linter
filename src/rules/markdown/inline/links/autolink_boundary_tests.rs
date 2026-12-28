use super::*;

#[test]
fn autolinks_skip_code_unclosed_and_whitespace_destinations() {
    let ctx = crate::rules::markdown::DocumentContext::new(
        std::path::Path::new("doc.md"),
        "`<https://x>`",
    );
    assert!(autolinks_on_line(0, &ctx.lines()[0], ctx.inline_code_spans()).is_empty());
    let ctx = crate::rules::markdown::DocumentContext::new(std::path::Path::new("doc.md"), "<");
    assert!(autolinks_on_line(0, &ctx.lines()[0], &[]).is_empty());
    let ctx = crate::rules::markdown::DocumentContext::new(
        std::path::Path::new("doc.md"),
        "<https://bad x>",
    );
    assert!(autolinks_on_line(0, &ctx.lines()[0], &[]).is_empty());
}
