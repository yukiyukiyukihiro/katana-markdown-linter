use super::*;

#[test]
fn expected_indent_covers_parent_combinations() {
    let unordered = UnorderedParentIndent {
        actual: 2,
        expected: 2,
    };
    let ordered = OrderedParentIndent {
        actual: 1,
        content: 3,
    };
    assert_eq!(
        expected_indent(4, 2, Some(unordered), Some(ordered)),
        Some(4)
    );
    assert_eq!(expected_indent(4, 2, Some(unordered), None), Some(4));
    assert_eq!(expected_indent(2, 2, None, Some(ordered)), Some(3));
    assert_eq!(expected_indent(4, 2, None, Some(ordered)), None);
    assert_eq!(expected_indent(0, 2, None, None), Some(0));
}

#[test]
fn ordered_marker_width_handles_multi_digit_markers() {
    assert_eq!(ordered_marker_width("12. item"), 4);
    assert_eq!(ordered_marker_width("item"), 0);
}

#[test]
fn observes_literal_and_continuation_lines() {
    let ctx = crate::rules::markdown::DocumentContext::new(
        std::path::Path::new("doc.md"),
        "1. item\n    continuation\n    ```\n    code\n    ```\n",
    );
    let meta = crate::rules::markdown::catalog::get_official_meta("MD007").unwrap();
    let mut parents = ListParents::default();
    let mut diagnostics = Vec::new();
    for (index, line) in ctx.lines().iter().enumerate() {
        parents.check_line(&ctx, index, line.text, 2, &meta, &mut diagnostics);
    }
    assert!(diagnostics.is_empty());
}

#[test]
fn prunes_parents_on_plain_text_and_clears_literal_state() {
    let ctx = crate::rules::markdown::DocumentContext::new(
        std::path::Path::new("doc.md"),
        "1. item\ntext\ncode\n",
    );
    let meta = crate::rules::markdown::catalog::get_official_meta("MD007").unwrap();
    let mut parents = ListParents::default();
    let mut diagnostics = Vec::new();
    parents.check_line(&ctx, 0, "1. item", 0, &meta, &mut diagnostics);
    parents.check_line(&ctx, 1, "text", 0, &meta, &mut diagnostics);
    parents.observe_literal("code", 0);
    assert!(diagnostics.is_empty());
}
