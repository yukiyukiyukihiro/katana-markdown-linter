use super::*;

#[test]
fn malformed_table_rows_are_rejected_after_parsing() {
    for text in ["| a |\n| b |", "| a | b |\n| --- |"] {
        let ctx = DocumentContext::new(std::path::Path::new("doc.md"), text);
        assert!(table_from_source(
            &ctx,
            SourceRange {
                start: 0,
                end: text.len(),
            },
        )
        .is_none());
    }
}
