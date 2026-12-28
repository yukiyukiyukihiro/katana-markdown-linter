use super::*;
use crate::rules::markdown::document::{LinkStyle, ResolvedLink};
use crate::rules::markdown::SourceRange;
use std::path::Path;

#[test]
fn replacement_helpers_validate_urls_labels_and_emails() {
    assert!(is_absolute_url("https://example.com"));
    assert!(is_absolute_url("git+ssh://example.com"));
    assert!(!is_absolute_url("bad_scheme:payload"));
    assert!(!is_absolute_url("relative/path"));
    assert!(plain_label("hello_world"));
    assert!(!plain_label("hello*world"));
    assert_eq!(
        expand_autolink("<user@example.com>", LinkStyle::Email),
        Some("[user@example.com](mailto:user@example.com)".into())
    );
    assert!(expand_autolink("<bad label>", LinkStyle::Autolink).is_none());
    assert!(underscores_inside_words("a_b"));
    assert!(!underscores_inside_words("_a_"));
}

#[test]
fn rejects_multiline_and_escaped_reference_replacements() {
    let ctx = DocumentContext::new(Path::new("x.md"), "<https://example.com\n>");
    let link = ResolvedLink {
        range: SourceRange {
            start: 0,
            end: ctx.content().len(),
        },
        style: LinkStyle::Autolink,
    };
    assert!(token(&ctx, link).is_none());
    assert!(suggest(
        &ctx,
        link,
        &Allowed {
            autolink: false,
            inline: true,
            full: true,
            collapsed: true,
            shortcut: true,
            url_inline: true,
        }
    )
    .is_none());
    assert_trailing_escape_rejected();
}

fn assert_trailing_escape_rejected() {
    let escaped = DocumentContext::new(Path::new("x.md"), "[x][r]\n\n[r]: https://example.com\\\n");
    let link = escaped.resolved_links()[0];
    let allowed = Allowed {
        autolink: true,
        inline: true,
        full: true,
        collapsed: true,
        shortcut: true,
        url_inline: false,
    };
    assert!(expand_reference(&escaped, link, "[x][r]", &allowed).is_none());
}

#[test]
fn converts_plain_absolute_reference_to_autolink() {
    let ctx = DocumentContext::new(
        Path::new("x.md"),
        "[https://example.com][r]\n\n[r]: https://example.com\n",
    );
    let link = ctx.resolved_links()[0];
    let allowed = Allowed {
        autolink: true,
        inline: true,
        full: true,
        collapsed: true,
        shortcut: true,
        url_inline: false,
    };
    assert_eq!(
        expand_reference(&ctx, link, "[https://example.com][r]", &allowed),
        Some("<https://example.com>".into())
    );
}

#[test]
fn suggests_inline_autolink_and_email_replacements() {
    let allowed = Allowed {
        autolink: true,
        inline: true,
        full: true,
        collapsed: true,
        shortcut: true,
        url_inline: true,
    };
    let inline = DocumentContext::new(
        Path::new("x.md"),
        "[https://example.com](https://example.com)",
    );
    assert_eq!(
        suggest(&inline, inline.resolved_links()[0], &allowed),
        Some("<https://example.com>".into())
    );

    let autolink = DocumentContext::new(Path::new("x.md"), "<https://example.com>");
    assert_eq!(
        suggest(&autolink, autolink.resolved_links()[0], &allowed),
        Some("[https://example.com](https://example.com)".into())
    );
    let email = DocumentContext::new(Path::new("x.md"), "<user@example.com>");
    assert_eq!(
        suggest(&email, email.resolved_links()[0], &allowed),
        Some("[user@example.com](mailto:user@example.com)".into())
    );
}

#[test]
fn suggests_full_and_shortcut_reference_replacements() {
    let allowed = Allowed {
        autolink: true,
        inline: true,
        full: true,
        collapsed: true,
        shortcut: true,
        url_inline: true,
    };
    let reference = DocumentContext::new(Path::new("x.md"), "[x][r]\n\n[r]: https://example.com\n");
    assert_eq!(
        suggest(&reference, reference.resolved_links()[0], &allowed),
        Some("[x](https://example.com)".into())
    );
    let shortcut = DocumentContext::new(Path::new("x.md"), "[r]\n\n[r]: https://example.com\n");
    assert_eq!(
        suggest(&shortcut, shortcut.resolved_links()[0], &allowed),
        Some("[r](https://example.com)".into())
    );
}

#[test]
fn rejects_unsupported_reference_shapes() {
    let allowed = Allowed {
        autolink: false,
        inline: false,
        full: true,
        collapsed: true,
        shortcut: true,
        url_inline: true,
    };
    let ctx = DocumentContext::new(Path::new("x.md"), "[x][r]\n\n[r]: https://example.com\n");
    assert!(suggest(&ctx, ctx.resolved_links()[0], &allowed).is_none());

    let multiline =
        DocumentContext::new(Path::new("x.md"), "[x][r]\n\n[r]:\n  https://example.com\n");
    assert!(expand_reference(
        &multiline,
        multiline.resolved_links()[0],
        "[x][r]",
        &Allowed {
            autolink: true,
            inline: true,
            full: true,
            collapsed: true,
            shortcut: true,
            url_inline: true,
        }
    )
    .is_none());
}
