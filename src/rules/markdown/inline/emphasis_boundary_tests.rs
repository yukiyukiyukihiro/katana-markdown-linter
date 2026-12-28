use super::*;

#[test]
fn parsed_span_rejects_non_marker_and_bad_flanking() {
    let ctx =
        crate::rules::markdown::DocumentContext::new(std::path::Path::new("doc.md"), "aa * a*");
    let short = crate::rules::markdown::ParsedEmphasisSpan {
        range: crate::rules::markdown::SourceRange { start: 0, end: 2 },
        kind: InlineEmphasisKind::Strong,
        semantic_scope: 0,
        block_scope: None,
    };
    assert!(parsed_span(&ctx.lines()[0], &short).is_none());
    let non_marker = crate::rules::markdown::ParsedEmphasisSpan {
        kind: InlineEmphasisKind::Emphasis,
        ..short
    };
    assert!(parsed_span(&ctx.lines()[0], &non_marker).is_none());
    let bad_flanking = crate::rules::markdown::ParsedEmphasisSpan {
        range: crate::rules::markdown::SourceRange { start: 3, end: 7 },
        ..non_marker
    };
    assert!(parsed_span(&ctx.lines()[0], &bad_flanking).is_none());
}
