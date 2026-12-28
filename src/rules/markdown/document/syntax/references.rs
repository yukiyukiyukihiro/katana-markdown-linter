use super::COMMONMARK_OPTIONS;
use crate::rules::markdown::document::SourceRange;
use crate::rules::markdown::inline::is_escaped;
use pulldown_cmark::{Parser, RefDefs};

const MAX_LABEL_CHARACTERS: usize = 999;

pub(in crate::rules::markdown::document) fn definition_ranges(
    source: &str,
    body_start: usize,
) -> Vec<(SourceRange, String)> {
    let mut definitions = body_definitions(&source[body_start..]);
    if body_start > 0 {
        for (range, _) in &mut definitions {
            range.start += body_start;
            range.end += body_start;
        }
    }
    definitions
}

fn body_definitions(source: &str) -> Vec<(SourceRange, String)> {
    if !source.contains("]:") {
        return Vec::new();
    }
    let parser = Parser::new_ext(source, COMMONMARK_OPTIONS);
    let originals = parser.reference_definitions();
    let mut definitions: Vec<_> = originals
        .iter()
        .map(|(name, def)| {
            let span = def.span.clone();
            (
                SourceRange {
                    start: span.start,
                    end: span.end,
                },
                name.to_owned(),
            )
        })
        .collect();
    if !definitions.is_empty() && source.matches("]:").count() > definitions.len() {
        collect_duplicates(source, originals, &mut definitions);
    }
    definitions.sort_unstable_by_key(|(range, _)| range.start);
    definitions
}

/* WHY: パーサーが保持するのは同名の先頭定義だけ。後続候補のラベルを
一時的に短い識別子に置き換え、同じパーサーで本文・HTMLと定義を区別する。 */
fn collect_duplicates(
    source: &str,
    originals: &RefDefs<'_>,
    definitions: &mut Vec<(SourceRange, String)>,
) {
    let (numbered, markers) = number_candidates(source, originals);
    if markers.is_empty() {
        return;
    }
    let parser = Parser::new_ext(&numbered, COMMONMARK_OPTIONS);
    for (_, def) in parser.reference_definitions().iter() {
        let Ok(index) = markers.binary_search_by_key(&def.span.start, |m| m.start) else {
            continue;
        };
        let marker = &markers[index];
        let last = markers.partition_point(|m| m.end <= def.span.end) - 1;
        let end = markers[last].original_end + (def.span.end - markers[last].end);
        let range = SourceRange {
            start: marker.original_start,
            end,
        };
        definitions.push((range, marker.name.clone()));
    }
}

struct Marker {
    start: usize,
    end: usize,
    original_start: usize,
    original_end: usize,
    name: String,
}

fn number_candidates(source: &str, originals: &RefDefs<'_>) -> (String, Vec<Marker>) {
    let mut numbered = String::with_capacity(source.len());
    let mut markers = Vec::new();
    let mut cursor = 0;
    let labels = (0usize..)
        .map(|i| format!("@{i}"))
        .filter(|id| originals.get(id).is_none());
    for ((start, end, name), label) in duplicate_candidates(source, originals).zip(labels) {
        numbered.push_str(&source[cursor..start]);
        let offset = numbered.len();
        numbered.push('[');
        numbered.push_str(&label);
        markers.push(Marker {
            start: offset,
            end: numbered.len(),
            original_start: start,
            original_end: end,
            name,
        });
        cursor = end;
    }
    numbered.push_str(&source[cursor..]);
    (numbered, markers)
}

fn duplicate_candidates<'a>(
    source: &'a str,
    originals: &'a RefDefs<'a>,
) -> impl Iterator<Item = (usize, usize, String)> + 'a {
    let mut lower = 0;
    source.match_indices("]:").filter_map(move |(end, _)| {
        if is_escaped(source, end) {
            return None;
        }
        let candidate = candidate_label(source, lower, end, originals);
        lower = end + 2;
        candidate.map(|(start, name)| (start, end, name))
    })
}

fn candidate_label(
    source: &str,
    lower: usize,
    end: usize,
    originals: &RefDefs<'_>,
) -> Option<(usize, String)> {
    let start = source[lower..end]
        .rmatch_indices('[')
        .map(|(index, _)| lower + index)
        .find(|&index| !is_escaped(source, index))?;
    let label = &source[start + 1..end];
    let name = if label.contains('\n') {
        multiline_name(source, start, end)?
    } else {
        if label.chars().count() > MAX_LABEL_CHARACTERS {
            return None;
        }
        label.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
    };
    let first = originals.get(&name)?;
    (start >= first.span.end).then_some((start, name))
}

fn multiline_name(source: &str, open: usize, close: usize) -> Option<String> {
    /* WHY: 引用記号や空行がラベルの一部になるかは、元の行頭を含めて判定する。 */
    let start = source[..open].rfind('\n').map_or(0, |i| i + 1);
    let candidate = format!("{}]: /url", &source[start..close]);
    let parser = Parser::new_ext(&candidate, COMMONMARK_OPTIONS);
    let (name, def) = parser.reference_definitions().iter().next()?;
    (def.span.start == open - start).then(|| name.to_owned())
}
