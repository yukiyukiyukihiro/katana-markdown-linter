use super::*;
use std::path::Path;

#[test]
fn chooses_tight_style_when_it_is_closer() {
    let ctx = DocumentContext::new(Path::new("doc.md"), "|A|B|\n|---|---|\n|C|D|\n");
    let table = &ctx.tables()[0];
    assert_eq!(closest_style(&ctx, table), TableStyle::Tight);
}

#[test]
fn chooses_compact_style_on_a_tie_or_when_closer() {
    let ctx = DocumentContext::new(Path::new("doc.md"), "| A | B |\n| --- | --- |\n| C | D |\n");
    let table = &ctx.tables()[0];

    assert_eq!(closest_style(&ctx, table), TableStyle::Compact);
}

#[test]
fn empty_table_is_not_safe_to_fix() {
    let ctx = DocumentContext::new(Path::new("doc.md"), "text");
    let table = TableBlock {
        start_line: 0,
        end_line: 0,
        range: crate::rules::markdown::SourceRange { start: 0, end: 0 },
        rows: Vec::new(),
    };
    assert!(!safe_to_fix(&table));
    let _ = ctx;
}
