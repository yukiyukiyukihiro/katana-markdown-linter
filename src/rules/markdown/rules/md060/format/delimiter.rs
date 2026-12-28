use super::{display_width, TableBlock};

const MIN_DELIMITER_WIDTH: usize = 3;

pub(super) fn column_widths(table: &TableBlock<'_>) -> Vec<usize> {
    let column_count = table.rows.first().map(|row| row.cells.len()).unwrap_or(0);
    let mut widths = vec![MIN_DELIMITER_WIDTH; column_count];
    for row in &table.rows {
        for (index, cell) in row.cells.iter().enumerate() {
            let minimum = if row.delimiter {
                minimum_width(cell.text)
            } else {
                0
            };
            widths[index] = widths[index].max(display_width(cell.text)).max(minimum);
        }
    }
    widths
}

fn colon_count(text: &str) -> usize {
    usize::from(text.starts_with(':')) + usize::from(text.ends_with(':'))
}

pub(super) fn minimum_width(text: &str) -> usize {
    MIN_DELIMITER_WIDTH + colon_count(text)
}

pub(super) fn header_widths(table: &TableBlock<'_>) -> Option<Vec<usize>> {
    /* WHY: 位置を揃えても配置記号と最低一つのハイフンを残せる列だけを修正する。 */
    table
        .rows
        .first()?
        .cells
        .iter()
        .zip(&table.rows.get(1)?.cells)
        .map(|(header, delimiter)| {
            let width = display_width(header.text);
            (width > colon_count(delimiter.text)).then_some(width)
        })
        .collect()
}

pub(super) fn normalize_delimiter(cell: &str, width: usize) -> String {
    let left = cell.starts_with(':');
    let right = cell.ends_with(':');
    let dash_count = width - colon_count(cell);
    format!(
        "{}{}{}",
        if left { ":" } else { "" },
        "-".repeat(dash_count),
        if right { ":" } else { "" }
    )
}
