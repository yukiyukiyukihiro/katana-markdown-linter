use super::ScopePreference;
use crate::rules::markdown::document::syntax::semantic::parse_semantic_index;
use crate::rules::markdown::inline::InlineEmphasisKind;

#[test]
fn nested_candidates_with_global_definitions_use_constant_inline_comparisons() {
    let paragraph = std::iter::repeat_n("***word***", 128)
        .collect::<Vec<_>>()
        .join(" ");
    let source = format!("{paragraph}\n\n[unused]: /destination\n\n[^note]: footnote\n");
    let index = parse_semantic_index(&source);
    let strong_spans = index
        .emphasis_spans
        .iter()
        .filter(|span| span.kind == InlineEmphasisKind::Strong)
        .collect::<Vec<_>>();
    assert_eq!(strong_spans.len(), 128);

    for span in strong_spans {
        let scope = &index.inline_scopes[span.semantic_scope];
        assert_eq!(scope.range.end - scope.range.start, 10);
        assert!(!scope.has_link_brackets);
        assert_eq!(
            index.scope_preference(span.range, span.semantic_scope, span.block_scope),
            ScopePreference::Inline(span.semantic_scope)
        );
        assert_eq!(
            index.compare_inline_scope(&source, span.range, "__word__", scope),
            Some(true)
        );
    }

    assert_linked_source_prefers_full_document();
}

fn assert_linked_source_prefers_full_document() {
    let linked_source = "***word*** [label]\n\n[label]: /destination\n\n[^note]: footnote\n";
    let linked_index = parse_semantic_index(linked_source);
    let linked_span = linked_index
        .emphasis_spans
        .iter()
        .find(|span| span.kind == InlineEmphasisKind::Strong)
        .expect("the linked source contains a strong span");
    assert_eq!(
        linked_index.scope_preference(
            linked_span.range,
            linked_span.semantic_scope,
            linked_span.block_scope,
        ),
        ScopePreference::FullDocument
    );
}

#[test]
fn missing_inline_context_falls_back_to_the_block_or_document() {
    let src = "a *word* here\n";
    let index = parse_semantic_index(src);
    let span = &index.emphasis_spans[0];
    let missing = usize::MAX;
    let block = span.block_scope.unwrap();
    assert_eq!(
        index.scope_preference(span.range, missing, Some(block)),
        ScopePreference::Block(block)
    );
    for block in [None, Some(block), Some(missing)] {
        for (replacement, ok) in [("_word_", true), ("word", false)] {
            assert_eq!(
                index.replacement_preserves_inline_semantics(
                    src,
                    span.range,
                    replacement,
                    missing,
                    block
                ),
                ok
            );
        }
    }
    let with_ref = parse_semantic_index("*word*\n\n[x]: /a\n");
    assert_eq!(
        with_ref.scope_preference(with_ref.emphasis_spans[0].range, 0, None),
        ScopePreference::FullDocument
    );
}

#[test]
fn invalid_local_event_ranges_trigger_the_whole_document_check() {
    let src = "*word*\n";
    let mut index = parse_semantic_index(src);
    let span = index.emphasis_spans[0];
    let block = span.block_scope.unwrap();
    index.block_scopes[block].event_range = 0..0;
    index.inline_scopes[span.semantic_scope].event_range = 0..0;
    for inline in [span.semantic_scope, usize::MAX] {
        assert!(index.replacement_preserves_inline_semantics(
            src,
            span.range,
            "_word_",
            inline,
            Some(block)
        ));
        assert!(!index.replacement_preserves_inline_semantics(
            src,
            span.range,
            "_other_",
            inline,
            Some(block)
        ));
    }
}
#[test]
fn out_of_bounds_replacements_and_nonparagraphs_are_rejected() {
    let src = "*word*\n";
    let index = parse_semantic_index(src);
    let span = index.emphasis_spans[0];
    let block = span.block_scope.unwrap();
    let broken = super::SourceRange {
        start: 0,
        end: src.len() + 1,
    };
    assert!(!index.replacement_preserves_inline_semantics(
        src,
        broken,
        "",
        span.semantic_scope,
        Some(block)
    ));
    assert!(super::inline_fragment_signature("# Title").is_none());
}

#[test]
fn adjacent_text_is_coalesced_at_the_end_of_a_fragment() {
    use super::SemanticEvent::Text;
    let items = [Text("a".into()), Text("b".into())];
    assert!(super::normalized_signature(&items) == [Text("ab".into())]);
}

#[test]
fn invalid_block_span_falls_back_to_document_semantics() {
    let source = "*word*\n";
    let mut index = parse_semantic_index(source);
    let span = index.emphasis_spans[0];
    let block = span.block_scope.unwrap();
    index.block_scopes[block].range.end = source.len() + 1;
    assert!(index.compare_block_or_full(source, span.range, "_word_", Some(block)));
    assert!(!index.compare_block_or_full(source, span.range, "_other_", Some(block)));
}

#[test]
fn local_comparisons_reject_an_incompatible_outer_marker() {
    let source = "A *word* here\n";
    let index = parse_semantic_index(source);
    let span = index.emphasis_spans[0];
    let inline = &index.inline_scopes[span.semantic_scope];
    assert_eq!(
        index.compare_inline_scope(source, span.range, "word", inline),
        None
    );
    assert!(index.compare_block_or_full(source, span.range, "_word_", span.block_scope));
    assert!(!index.compare_block_or_full(source, span.range, "word", None));
}
