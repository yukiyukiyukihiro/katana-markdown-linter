use super::scan::{angle_destination_end, find_unescaped};
use super::types::ReferenceDefinition;
use crate::rules::markdown::document::{DocumentContext, SourceRange};
use std::collections::HashMap;

pub(in crate::rules::markdown) fn normalize_label(label: &str) -> String {
    let mut parts = label.split_ascii_whitespace();
    let Some(first) = parts.next() else {
        return String::new();
    };
    let Some(second) = parts.next() else {
        return unicase::UniCase::new(first).to_folded_case();
    };
    let mut joined = String::with_capacity(label.len());
    joined.push_str(first);
    for part in std::iter::once(second).chain(parts) {
        joined.push(' ');
        joined.push_str(part);
    }
    unicase::UniCase::new(joined).to_folded_case()
}

#[derive(Default)]
pub(in crate::rules::markdown) struct ReferenceIndex<'a> {
    entries: Vec<ReferenceDefinition<'a>>,
    first: HashMap<String, usize>,
    duplicates: Vec<usize>,
}

impl<'a> ReferenceIndex<'a> {
    pub(in crate::rules::markdown) fn new(
        ctx: &DocumentContext<'a>,
        ranges: Vec<(SourceRange, String)>,
    ) -> Self {
        let mut index = Self::default();
        for (range, name) in ranges {
            let Some(definition) = definition(ctx, range) else {
                continue;
            };
            let pos = index.entries.len();
            let first = index.first.entry(normalize_label(&name)).or_insert(pos);
            if *first != pos {
                index.duplicates.push(pos);
            }
            index.entries.push(definition);
        }
        index
    }

    pub(in crate::rules::markdown) fn entries(&self) -> &[ReferenceDefinition<'a>] {
        &self.entries
    }

    pub(in crate::rules::markdown) fn get(&self, key: &str) -> Option<&ReferenceDefinition<'a>> {
        self.first.get(key).map(|&index| &self.entries[index])
    }

    pub(in crate::rules::markdown) fn duplicates(
        &self,
    ) -> impl Iterator<Item = &ReferenceDefinition<'a>> {
        self.duplicates.iter().map(|&index| &self.entries[index])
    }

    pub(in crate::rules::markdown) fn overlaps(&self, range: SourceRange) -> bool {
        let i = self
            .entries
            .partition_point(|def| def.full_range.start < range.end);
        i > 0 && self.entries[i - 1].full_range.end > range.start
    }
}

fn definition<'a>(
    ctx: &DocumentContext<'a>,
    full_range: SourceRange,
) -> Option<ReferenceDefinition<'a>> {
    let source = ctx.content();
    let text = source.get(..full_range.end)?;
    let start = full_range.start + 1;
    let end = find_unescaped(text, start, b']')?;
    let label_range = SourceRange { start, end };
    let destination_range = reference_destination(text, end + 2)?;
    Some(ReferenceDefinition {
        line: ctx.offset_to_position(full_range.start).0 - 1,
        label: &source[start..end],
        destination: &source[destination_range.start..destination_range.end],
        label_range,
        destination_range,
        full_range,
    })
}

fn reference_destination(source: &str, offset: usize) -> Option<SourceRange> {
    let rest = source.get(offset..)?.trim_start_matches([' ', '\t']);
    let rest = if rest.starts_with(['\r', '\n']) {
        rest.trim_start_matches(['\n', '\r', ' ', '\t', '>'])
    } else {
        rest
    };
    let start = source.len() - rest.len();
    if rest.starts_with('<') {
        let end = angle_destination_end(source, start + 1)?;
        Some(SourceRange {
            start: start + 1,
            end,
        })
    } else {
        let len = rest
            .find(|c: char| c.is_ascii_whitespace())
            .unwrap_or(rest.len());
        Some(SourceRange {
            start,
            end: start + len,
        })
    }
}
