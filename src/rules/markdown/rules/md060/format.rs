use super::options::{ConfiguredStyle, TableStyle, TableStyleOptions};
use crate::rules::markdown::{DocumentContext, TableBlock, TableRow};
use unicode_width::UnicodeWidthStr;

mod delimiter;
use delimiter::{column_widths, header_widths, minimum_width, normalize_delimiter};

#[cfg(test)]
mod tests;

pub(super) fn safe_fix<'a>(
    ctx: &DocumentContext<'a>,
    options: &TableStyleOptions,
    table: &TableBlock<'a>,
) -> Option<String> {
    if !safe_to_fix(table) {
        return None;
    }
    let style = match options.style {
        ConfiguredStyle::Style(style) => style,
        ConfiguredStyle::Any if options.aligned_delimiter => TableStyle::Aligned,
        ConfiguredStyle::Any => closest_style(ctx, table),
    };
    let widths = match style {
        TableStyle::Aligned => column_widths(table),
        _ if options.aligned_delimiter => header_widths(table)?,
        _ => Vec::new(),
    };
    let padding = if style == TableStyle::Tight { "" } else { " " };
    table
        .render_rows(ctx, |row| match style {
            TableStyle::Aligned => format_aligned_row(&widths, row),
            _ => format_simple_row(row, padding, &widths),
        })
        .filter(|output| output != &ctx.content()[table.range.start..table.range.end])
}

fn safe_to_fix(table: &TableBlock<'_>) -> bool {
    let Some(first) = table.rows.first() else {
        return false;
    };
    table.rows.iter().all(|row| {
        row.safe_to_fix
            && row.cells.len() == first.cells.len()
            && row.leading_pipe == first.leading_pipe
            && row.trailing_pipe == first.trailing_pipe
    })
}

fn closest_style<'a>(ctx: &DocumentContext<'a>, table: &TableBlock<'a>) -> TableStyle {
    let compact_distance = table
        .rows
        .iter()
        .filter(|row| line_text(ctx, row).trim() != format_simple_row(row, " ", &[]))
        .count();
    let tight_distance = table
        .rows
        .iter()
        .filter(|row| line_text(ctx, row).trim() != format_simple_row(row, "", &[]))
        .count();
    if tight_distance < compact_distance {
        TableStyle::Tight
    } else {
        TableStyle::Compact
    }
}

fn format_simple_row(row: &TableRow<'_>, padding: &str, widths: &[usize]) -> String {
    if !row.delimiter {
        return format_simple_row_for_match(row, padding);
    }
    let cells = row
        .cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            let width = widths
                .get(i)
                .copied()
                .unwrap_or_else(|| minimum_width(cell.text));
            normalize_delimiter(cell.text, width)
        })
        .collect::<Vec<_>>();
    render_cells(row, cells.iter().map(String::as_str), padding)
}

pub(super) fn format_simple_row_for_match(row: &TableRow<'_>, padding: &str) -> String {
    render_cells(row, row.cells.iter().map(|cell| cell.text), padding)
}

fn render_cells<'a>(
    row: &TableRow<'_>,
    cells: impl Iterator<Item = &'a str>,
    padding: &str,
) -> String {
    let mut output = String::with_capacity(row.range.end - row.range.start);
    if row.leading_pipe {
        output.push('|');
        output.push_str(padding);
    }
    for (index, cell) in cells.enumerate() {
        if index > 0 {
            output.push_str(padding);
            output.push('|');
            output.push_str(padding);
        }
        output.push_str(cell);
    }
    if row.trailing_pipe {
        output.push_str(padding);
        output.push('|');
    }
    output
}

fn format_aligned_row(widths: &[usize], row: &TableRow<'_>) -> String {
    let mut cells = Vec::new();
    for (index, cell) in row.cells.iter().enumerate() {
        let width = widths[index];
        let text = if row.delimiter {
            normalize_delimiter(cell.text, width)
        } else {
            cell.text.to_string()
        };
        cells.push(pad_to_width(&text, width));
    }
    render_cells(row, cells.iter().map(String::as_str), " ")
}

pub(super) fn pipe_positions(line: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    let mut start = 0;
    let mut width = 0;
    for (index, _) in line.match_indices('|') {
        if crate::rules::markdown::inline::is_escaped(line, index) {
            continue;
        }
        /* WHY: 区切りごとに行頭から表示幅を計算し直すと、列数に対して二次時間になる。 */
        width += display_width(&line[start..index]);
        positions.push(width);
        start = index + 1;
        width += 1;
    }
    positions
}

pub(super) fn line_text<'a>(ctx: &DocumentContext<'a>, row: &TableRow<'a>) -> &'a str {
    ctx.lines()[row.line].text
}

fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

fn pad_to_width(text: &str, width: usize) -> String {
    let mut output = text.to_string();
    output.push_str(&" ".repeat(width.saturating_sub(display_width(text))));
    output
}
