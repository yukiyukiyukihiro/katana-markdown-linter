use super::types::{DocumentContext, LineInfo, SourceRange, TableBlock, TableCell, TableRow};
use crate::rules::markdown::inline::is_escaped;

const MIN_DELIMITER_CELL_WIDTH: usize = 1;

pub(super) fn extract_tables<'a>(ctx: &DocumentContext<'a>) -> Vec<TableBlock<'a>> {
    let Some(parsed) = ctx.syntax().blocks(ctx.content(), ctx.lines()) else {
        return Vec::new();
    };
    parsed
        .tables
        .iter()
        .filter_map(|source| table_from_source(ctx, *source))
        .collect()
}

fn table_from_source<'a>(ctx: &DocumentContext<'a>, source: SourceRange) -> Option<TableBlock<'a>> {
    let lines = ctx.lines();
    let start = ctx.offset_to_position(source.start).0 - 1;
    let end = ctx.offset_to_position(source.end.checked_sub(1)?).0 - 1;
    if end <= start
        || !ctx.content()[lines[start].content_range.start..source.start]
            .trim()
            .is_empty()
    {
        return None;
    }
    let rows = (start..=end)
        .map(|i| parse_table_row(i, &lines[i], i == start + 1))
        .collect::<Option<Vec<_>>>()?;
    if !rows[1].delimiter || rows[0].cells.len() != rows[1].cells.len() {
        return None;
    }
    Some(TableBlock {
        start_line: start,
        end_line: end,
        range: SourceRange {
            start: lines[start].content_range.start,
            end: lines[end].full_range.end,
        },
        rows,
    })
}

impl<'a> TableBlock<'a> {
    pub(in crate::rules::markdown) fn render_rows(
        &self,
        ctx: &DocumentContext<'_>,
        format: impl Fn(&TableRow<'a>) -> String,
    ) -> Option<String> {
        let mut output = String::new();
        let header = ctx.lines()[self.start_line].text;
        let prefix = &header[..header.len() - header.trim_start_matches([' ', '\t']).len()];
        for row in &self.rows {
            let line = &ctx.lines()[row.line];
            output.push_str(prefix);
            output.push_str(&format(row));
            output.push_str(&ctx.content()[line.content_range.end..line.full_range.end]);
        }
        let original = &ctx.content()[self.range.start..self.range.end];
        super::MarkdownSemanticSignature::new(original)
            .matches(&output)
            .then_some(output)
    }
}

fn parse_table_row<'a>(
    line_index: usize,
    line: &LineInfo<'a>,
    is_separator: bool,
) -> Option<TableRow<'a>> {
    let trimmed = line.text.trim_matches([' ', '\t']);
    if trimmed.is_empty() {
        return None;
    }
    let leading_pipe = trimmed.starts_with('|');
    let trailing_pipe = trimmed.ends_with('|') && !is_escaped(trimmed, trimmed.len() - 1);
    let safe_to_fix = !trimmed.contains("\\|") && !trimmed.contains('`');
    let (inner, inner_start) = table_inner(line, trimmed, leading_pipe, trailing_pipe);
    let cells = parse_table_cells(inner, inner_start);
    let delimiter = is_separator && cells.iter().all(|cell| is_delimiter_cell(cell.text));
    Some(TableRow {
        line: line_index,
        cells,
        leading_pipe,
        trailing_pipe,
        delimiter,
        safe_to_fix,
        range: line.content_range,
    })
}

fn table_inner<'a>(
    line: &LineInfo<'a>,
    trimmed: &'a str,
    leading_pipe: bool,
    trailing_pipe: bool,
) -> (&'a str, usize) {
    let mut inner = trimmed;
    let mut inner_start = line.content_range.start + line.text.find(trimmed).unwrap_or(0);
    if leading_pipe {
        inner = &inner[1..];
        inner_start += 1;
    }
    if trailing_pipe {
        inner = &inner[..inner.len().saturating_sub(1)];
    }
    (inner, inner_start)
}

fn parse_table_cells<'a>(inner: &'a str, inner_start: usize) -> Vec<TableCell<'a>> {
    let mut cells = Vec::new();
    let mut cell_start = inner_start;
    let separators = inner
        .match_indices('|')
        .filter_map(|(index, _)| (!is_escaped(inner, index)).then_some(index));
    let mut relative_start = 0;
    for end in separators.chain(std::iter::once(inner.len())) {
        let raw = &inner[relative_start..end];
        let left_trim = raw.len() - raw.trim_start_matches([' ', '\t']).len();
        let text = raw.trim_matches([' ', '\t']);
        let start = cell_start + left_trim;
        cells.push(TableCell {
            text,
            range: SourceRange {
                start,
                end: start + text.len(),
            },
        });
        cell_start += raw.len() + 1;
        relative_start = end + 1;
    }
    cells
}

fn is_delimiter_cell(cell: &str) -> bool {
    let trimmed = cell.trim();
    let core = trimmed.strip_prefix(':').unwrap_or(trimmed);
    let core = core.strip_suffix(':').unwrap_or(core);
    core.len() >= MIN_DELIMITER_CELL_WIDTH && core.bytes().all(|byte| byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_line_and_interrupted_tables_do_not_produce_a_rewrite_target() {
        for text in ["| a |", "| a |\n\n| --- |"] {
            let ctx = DocumentContext::new(std::path::Path::new("doc.md"), text);
            let range = SourceRange {
                start: 0,
                end: text.len(),
            };
            assert!(table_from_source(&ctx, range).is_none());
        }
    }
}

#[cfg(test)]
#[path = "tables_boundary_tests.rs"]
mod boundary_tests;
