use super::*;
use crate::rules::markdown::{DocumentContext, SourceRange};
use std::path::Path;

#[test]
fn valid_destination_survives_malformed_neighbors() {
    let source = r#"[broken [ok](folder/a(b)c\)d "title") [bad](<dest>extra)
<https://not a link> <https://unfinished"#;
    let ctx = DocumentContext::new(Path::new("doc.md"), source);
    let links = ctx.inline_links();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].text, Some("ok"));
    assert_eq!(links[0].destination, Some(r"folder/a(b)c\)d"));
    for kind in [
        InlineLinkKind::ReferenceCollapsed,
        InlineLinkKind::ImageReferenceCollapsed,
    ] {
        assert!(kind.is_collapsed_reference());
    }
    assert!(!links[0].kind.is_collapsed_reference());
}

#[test]
fn malformed_reference_ranges_and_reversed_links_are_ignored() {
    let ctx = DocumentContext::new(Path::new("doc.md"), "(unclosed\n(label)[broken");
    for line in ctx.lines() {
        assert!(reversed_links_on_line(line, &ctx).is_empty());
    }
    let range = SourceRange {
        start: 0,
        end: ctx.content().len(),
    };
    assert!(ReferenceIndex::new(&ctx, vec![(range, "missing".into())])
        .entries()
        .is_empty());
}

#[test]
fn delimiter_checks_require_content_and_utf8_boundaries() {
    let source = "日*a*";
    for (start, end, scope) in [
        (1, 6, "*a*"),
        (3, 9, "*a*"),
        (3, 6, "abc"),
        (3, 6, "***"),
        (3, 6, "*ab"),
    ] {
        assert!(!isolated_outer_delimiter_scope(
            source,
            SourceRange { start, end },
            scope,
            scope
        ));
    }
    assert!(!delimiters::target_delimiters_can_wrap("**", 0, 2, 1, '*'));
}
