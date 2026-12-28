mod autolink;
mod bracket;
mod destination;
mod reference;

use super::scan::{inside_code_span, is_escaped};
use super::types::{InlineCodeSpan, InlineLink, InlineLinkKind};
use crate::rules::markdown::document::{LineInfo, SourceRange};
use crate::rules::markdown::DocumentContext;
use autolink::autolinks_on_line;
use bracket::matching_bracket;
use destination::parse_inline_destination;
use reference::reference_link;

pub(in crate::rules::markdown) fn extract_inline_links<'a>(
    ctx: &DocumentContext<'a>,
) -> Vec<InlineLink<'a>> {
    let mut links = Vec::new();
    let spans = ctx.inline_code_spans();
    for (idx, line) in ctx.lines().iter().enumerate() {
        if ctx.is_code_line(idx) || ctx.references().overlaps(line.content_range) {
            continue;
        }
        links.extend(markdown_links_on_line(ctx, idx, line, spans));
        links.extend(autolinks_on_line(idx, line, spans));
    }
    links.sort_by_key(|link| link.full_range.start);
    links
}

fn markdown_links_on_line<'a>(
    ctx: &DocumentContext<'a>,
    line_index: usize,
    line: &LineInfo<'a>,
    code_spans: &[InlineCodeSpan],
) -> Vec<InlineLink<'a>> {
    let mut links = Vec::new();
    let mut cursor = 0;
    while let Some((full_start_local, text_open_local, image)) =
        next_link_open(line, code_spans, cursor)
    {
        let Some(text_close_local) = matching_bracket(line, text_open_local, code_spans) else {
            cursor = text_open_local + 1;
            continue;
        };
        cursor = text_close_local + 1;
        let Some(link) = link_after_text(
            line_index,
            line,
            full_start_local,
            text_open_local + 1,
            text_close_local,
            cursor,
            image,
        ) else {
            continue;
        };
        if !overlaps_next_link(ctx, &link, line.content_range.start + cursor) {
            cursor = link.full_range.end - line.content_range.start;
            links.push(link);
        }
    }
    links
}

fn overlaps_next_link(
    ctx: &DocumentContext<'_>,
    link: &InlineLink<'_>,
    label_start: usize,
) -> bool {
    link.kind.is_reference()
        && matches!(
            ctx.content().as_bytes().get(link.full_range.end),
            Some(b'[' | b'(')
        )
        && ctx.resolved_link_at(label_start)
}

fn link_after_text<'a>(
    line_index: usize,
    line: &LineInfo<'a>,
    full_start_local: usize,
    text_start_local: usize,
    text_close_local: usize,
    after_text: usize,
    image: bool,
) -> Option<InlineLink<'a>> {
    match line.text.as_bytes().get(after_text) {
        Some(b'(') => inline_destination_link(
            line_index,
            line,
            full_start_local,
            text_start_local,
            text_close_local,
            after_text,
            image,
        ),
        Some(b'[') => reference_link(
            line_index,
            line,
            full_start_local,
            text_start_local,
            text_close_local,
            after_text,
            image,
        ),
        _ => None,
    }
}

fn next_link_open(
    line: &LineInfo<'_>,
    code_spans: &[InlineCodeSpan],
    cursor: usize,
) -> Option<(usize, usize, bool)> {
    let bytes = line.text.as_bytes();
    let mut scan = cursor;
    while scan < bytes.len() {
        let offset = line.content_range.start + scan;
        if inside_code_span(code_spans, offset) {
            scan += 1;
            continue;
        }
        if bytes[scan] == b'!' && bytes.get(scan + 1) == Some(&b'[') && !is_escaped(line.text, scan)
        {
            return Some((scan, scan + 1, true));
        }
        if bytes[scan] == b'[' && !is_escaped(line.text, scan) {
            return Some((scan, scan, false));
        }
        scan += 1;
    }
    None
}

fn inline_destination_link<'a>(
    line_index: usize,
    line: &LineInfo<'a>,
    full_start_local: usize,
    text_start_local: usize,
    text_close_local: usize,
    destination_open_local: usize,
    image: bool,
) -> Option<InlineLink<'a>> {
    let destination = parse_inline_destination(line.text, destination_open_local)?;
    Some(InlineLink {
        line: line_index,
        kind: if image {
            InlineLinkKind::ImageInline
        } else {
            InlineLinkKind::Inline
        },
        text: Some(&line.text[text_start_local..text_close_local]),
        label: None,
        destination: Some(&line.text[destination.destination_start..destination.destination_end]),
        text_range: Some(SourceRange {
            start: line.content_range.start + text_start_local,
            end: line.content_range.start + text_close_local,
        }),
        label_range: None,
        destination_range: Some(SourceRange {
            start: line.content_range.start + destination.destination_start,
            end: line.content_range.start + destination.destination_end,
        }),
        full_range: SourceRange {
            start: line.content_range.start + full_start_local,
            end: line.content_range.start + destination.full_end,
        },
    })
}

#[cfg(test)]
#[path = "boundary_tests.rs"]
mod boundary_tests;
