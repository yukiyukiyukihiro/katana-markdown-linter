use super::format::{format_simple_row_for_match, line_text, pipe_positions};
use super::options::{ConfiguredStyle, TableStyle, TableStyleOptions};
use crate::rules::markdown::{DocumentContext, TableBlock};

const HEADER_AND_DELIMITER_ROWS: usize = 2;

pub(super) fn table_matches<'a>(
    ctx: &DocumentContext<'a>,
    options: &TableStyleOptions,
    table: &TableBlock<'a>,
) -> bool {
    let style_ok = match options.style {
        ConfiguredStyle::Any => {
            matches_style(ctx, table, TableStyle::Aligned)
                || matches_style(ctx, table, TableStyle::Compact)
                || matches_style(ctx, table, TableStyle::Tight)
        }
        ConfiguredStyle::Style(style) => matches_style(ctx, table, style),
    };
    style_ok && (!options.aligned_delimiter || delimiter_aligned_with_header(ctx, table))
}

fn matches_style<'a>(ctx: &DocumentContext<'a>, table: &TableBlock<'a>, style: TableStyle) -> bool {
    match style {
        TableStyle::Aligned => rows_have_same_pipe_positions(ctx, table),
        TableStyle::Compact => table
            .rows
            .iter()
            .all(|row| line_text(ctx, row).trim() == format_simple_row_for_match(row, " ")),
        TableStyle::Tight => table
            .rows
            .iter()
            .all(|row| line_text(ctx, row).trim() == format_simple_row_for_match(row, "")),
    }
}

fn rows_have_same_pipe_positions<'a>(ctx: &DocumentContext<'a>, table: &TableBlock<'a>) -> bool {
    let Some(first) = table.rows.first() else {
        return true;
    };
    let expected = pipe_positions(line_text(ctx, first));
    table
        .rows
        .iter()
        .skip(1)
        .all(|row| pipe_positions(line_text(ctx, row)) == expected)
}

fn delimiter_aligned_with_header<'a>(ctx: &DocumentContext<'a>, table: &TableBlock<'a>) -> bool {
    if table.rows.len() < HEADER_AND_DELIMITER_ROWS {
        return true;
    }
    pipe_positions(line_text(ctx, &table.rows[0])) == pipe_positions(line_text(ctx, &table.rows[1]))
}

#[cfg(test)]
mod coverage_tests {
    use super::*;
    use crate::rules::markdown::rules::md060::options::{ConfiguredStyle, TableStyleOptions};
    use std::path::Path;

    #[test]
    fn matching_accepts_empty_and_checks_delimiter_alignment() {
        let ctx = DocumentContext::new(Path::new("x.md"), "| A | B |\n| --- | --- |\n| C | D |\n");
        let table = ctx.tables();
        let options = TableStyleOptions {
            style: ConfiguredStyle::Any,
            aligned_delimiter: true,
        };
        assert!(!table_matches(&ctx, &options, &table[0]));
        let mut sparse = table[0].clone();
        sparse.rows.clear();
        assert!(rows_have_same_pipe_positions(&ctx, &sparse));
        assert!(delimiter_aligned_with_header(&ctx, &sparse));
        let aligned = DocumentContext::new(Path::new("x.md"), "| ABC | DEF |\n| --- | --- |\n");
        assert!(table_matches(&aligned, &options, &aligned.tables()[0]));
    }
}
