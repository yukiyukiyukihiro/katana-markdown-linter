use super::semantic::collector::SemanticIndexBuilder;
use super::semantic::SemanticIndex;
use super::COMMONMARK_OPTIONS;
use crate::rules::markdown::document::types::{BlockRange, FenceKind, LineInfo, SourceRange};
use crate::rules::markdown::document::{LinkStyle, ResolvedLink};
use crate::rules::markdown::inline::InlineCodeSpan;
use pulldown_cmark::{CodeBlockKind, Event, LinkType, Parser, Tag, TagEnd};

#[derive(Default)]
pub(in crate::rules::markdown::document) struct ParsedSyntax {
    pub(in crate::rules::markdown::document) code_blocks: Vec<BlockRange>,
    pub(in crate::rules::markdown::document) indented: Vec<SourceRange>,
    pub(in crate::rules::markdown::document) tables: Vec<SourceRange>,
    quote_starts: Vec<usize>,
    quote_ends: Vec<usize>,
    pub(super) links: Vec<ResolvedLink>,
    pub(super) code_spans: Vec<InlineCodeSpan>,
    pub(super) html_spans: Vec<SourceRange>,
    pub(in crate::rules::markdown::document) html_blocks: Vec<SourceRange>,
    pub(in crate::rules::markdown::document) fenced_code_content_at_eof: bool,
}

impl ParsedSyntax {
    pub(in crate::rules::markdown::document) fn shared_quote_depth(&self, offset: usize) -> usize {
        /* WHY: 境界で始まる引用と境界までで終わる引用は、挿入する空行を含まない。 */
        self.quote_starts.partition_point(|&start| start < offset)
            - self.quote_ends.partition_point(|&end| end <= offset)
    }

    pub(super) fn parse(content: &str, lines: &[LineInfo<'_>]) -> (Self, SemanticIndex) {
        let mut syntax = Self::default();
        let parser = Parser::new_ext(content, COMMONMARK_OPTIONS).into_offset_iter();
        let has_reference_definitions = parser.reference_definitions().iter().next().is_some();
        let mut semantic_builder =
            SemanticIndexBuilder::new(has_reference_definitions, content.contains("[^"));
        let mut in_fenced_code = false;
        for (event, range) in parser {
            semantic_builder.push(&event, range.clone());
            syntax.record_event(event, range, content, lines, &mut in_fenced_code);
        }
        (syntax, semantic_builder.finish(content))
    }

    fn record_event(
        &mut self,
        event: Event<'_>,
        range: std::ops::Range<usize>,
        content: &str,
        lines: &[LineInfo<'_>],
        in_fenced_code: &mut bool,
    ) {
        let source = SourceRange {
            start: range.start,
            end: range.end,
        };
        match event {
            Event::Start(Tag::Link { link_type, .. } | Tag::Image { link_type, .. }) => {
                self.record_link(source, link_type, content)
            }
            Event::Start(Tag::Table(_)) => self.tables.push(source),
            Event::Start(Tag::BlockQuote(_)) => self.quote_starts.push(range.start),
            Event::End(TagEnd::BlockQuote(_)) => self.quote_ends.push(range.end),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Indented)) => self.indented.push(source),
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(_))) => {
                *in_fenced_code = true;
                self.record_fenced_block(&range, content, lines);
            }
            Event::End(TagEnd::CodeBlock) => *in_fenced_code = false,
            Event::Text(_) if *in_fenced_code && range.end == content.len() => {
                self.fenced_code_content_at_eof = true;
            }
            Event::InlineHtml(_) | Event::Html(_) => {
                self.html_spans.push(source);
            }
            Event::Start(Tag::HtmlBlock) => self.html_blocks.push(source),
            Event::Code(_) => self.record_code_span(&range, content, lines),
            _ => {}
        }
    }

    pub(super) fn body_links(content: &str, start: usize) -> Vec<ResolvedLink> {
        /* WHY: YAML 内の同名定義が本文の参照を解決しないよう、解析前に範囲を区切る。 */
        let mut syntax = Self::default();
        let body = Parser::new_ext(&content[start..], COMMONMARK_OPTIONS);
        for (event, range) in body.into_offset_iter() {
            if let Event::Start(Tag::Link { link_type, .. } | Tag::Image { link_type, .. }) = event
            {
                let source = SourceRange {
                    start: start + range.start,
                    end: start + range.end,
                };
                syntax.record_link(source, link_type, content);
            }
        }
        syntax.links
    }

    fn record_link(&mut self, mut range: SourceRange, link_type: LinkType, content: &str) {
        let style = match link_type {
            LinkType::Inline => LinkStyle::Inline,
            LinkType::Reference => LinkStyle::Full,
            LinkType::Collapsed => {
                /* WHY: pulldown-cmark の範囲は折りたたみ参照の末尾の [] を含まない。 */
                if content[range.end..].starts_with("[]")
                    && !content[range.start..range.end].ends_with("][]")
                {
                    range.end += "[]".len();
                }
                LinkStyle::Collapsed
            }
            LinkType::Shortcut => LinkStyle::Shortcut,
            LinkType::Autolink => LinkStyle::Autolink,
            LinkType::Email => LinkStyle::Email,
            _ => return,
        };
        self.links.push(ResolvedLink { range, style });
    }

    fn record_fenced_block(
        &mut self,
        range: &std::ops::Range<usize>,
        content: &str,
        lines: &[LineInfo<'_>],
    ) {
        let start_line = line_at(lines, range.start);
        let end_line = line_at(lines, range.end.saturating_sub(1));
        self.code_blocks.push(BlockRange {
            start_line,
            end_line,
            fence: if content.as_bytes()[range.start] == b'~' {
                FenceKind::Tilde
            } else {
                FenceKind::Backtick
            },
            range: SourceRange {
                start: lines[start_line].content_range.start,
                end: lines[end_line].full_range.end,
            },
        });
    }

    fn record_code_span(
        &mut self,
        range: &std::ops::Range<usize>,
        content: &str,
        lines: &[LineInfo<'_>],
    ) {
        let marker_len = content.as_bytes()[range.start..range.end]
            .iter()
            .take_while(|byte| **byte == b'`')
            .count();
        self.code_spans.push(InlineCodeSpan {
            line: line_at(lines, range.start),
            marker_len,
            content_range: SourceRange {
                start: range.start + marker_len,
                end: range.end - marker_len,
            },
            full_range: SourceRange {
                start: range.start,
                end: range.end,
            },
            closed: true,
        });
    }
}

fn line_at(lines: &[LineInfo<'_>], offset: usize) -> usize {
    lines
        .partition_point(|line| line.content_range.start <= offset)
        .saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed_links_include_trailing_brackets_exactly_once() {
        let text = "[a][][]";
        let mut syntax = ParsedSyntax::default();
        for end in [3, 5] {
            syntax.record_link(SourceRange { start: 0, end }, LinkType::Collapsed, text);
        }
        syntax.record_link(
            SourceRange { start: 0, end: 3 },
            LinkType::ShortcutUnknown,
            text,
        );
        assert_eq!(syntax.links.len(), 2);
        assert!(syntax.links.iter().all(|link| link.range.end == 5));
    }
}

#[cfg(test)]
#[path = "parsed_boundary_tests.rs"]
mod boundary_tests;
