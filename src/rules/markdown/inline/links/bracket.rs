use super::super::scan::inside_code_span;
use super::super::types::InlineCodeSpan;
use crate::rules::markdown::LineInfo;

pub(super) fn matching_bracket(
    line: &LineInfo<'_>,
    open_bracket: usize,
    code_spans: &[InlineCodeSpan],
) -> Option<usize> {
    let bytes = line.text.as_bytes();
    let mut cursor = open_bracket + 1;
    let mut depth = 1usize;
    while cursor < bytes.len() {
        if !matches!(bytes[cursor], b'[' | b']')
            || inside_code_span(code_spans, line.content_range.start + cursor)
            || super::super::scan::is_escaped(line.text, cursor)
        {
            cursor += 1;
            continue;
        }
        match bytes[cursor] {
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(cursor);
                }
            }
            _ => {}
        }
        cursor += 1;
    }
    None
}
