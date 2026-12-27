use crate::rules::markdown::{
    BlockRange, DiagnosticFix, DiagnosticSeverity, DocumentContext, FenceKind, MarkdownDiagnostic,
    MarkdownRule, OfficialRuleMeta,
};
use crate::types::RuleConfig;
use std::path::Path;

const MIN_FENCE_MARKER_LENGTH: usize = 3;
const MAX_FENCE_INDENT: usize = 3;

/// MD048 / code-fence-style — Code fence style.
pub struct CodeFenceStyleRule;

impl MarkdownRule for CodeFenceStyleRule {
    fn id(&self) -> &'static str {
        "MD048"
    }

    fn official_meta(&self) -> Option<OfficialRuleMeta> {
        let mut meta = crate::rules::markdown::catalog::get_official_meta("MD048")?;
        meta.is_fixable = true;
        Some(meta)
    }

    fn evaluate(&self, file_path: &Path, content: &str) -> Vec<MarkdownDiagnostic> {
        let ctx = DocumentContext::new(file_path, content);
        self.evaluate_context(&ctx, None)
    }

    fn evaluate_context(
        &self,
        ctx: &DocumentContext<'_>,
        config: Option<&RuleConfig>,
    ) -> Vec<MarkdownDiagnostic> {
        let meta = self.official_meta().expect("always Some for MD048");
        let Some(expected) = expected_fence_kind(ctx, config) else {
            return Vec::new();
        };

        ctx.code_blocks()
            .iter()
            .filter(|block| block.fence != expected)
            .map(|block| {
                let range = ctx.diagnostic_range(block.range);
                MarkdownDiagnostic {
                    file: ctx.file_path().to_path_buf(),
                    severity: DiagnosticSeverity::Warning,
                    range: range.clone(),
                    message: meta.description.to_string(),
                    rule_id: meta.code.to_string(),
                    official_meta: Some(meta.clone()),
                    fix_info: safe_fix(ctx, block, expected).map(|replacement| DiagnosticFix {
                        start_line: range.start_line,
                        start_column: range.start_column,
                        end_line: range.end_line,
                        end_column: range.end_column,
                        replacement,
                    }),
                }
            })
            .collect()
    }
}

fn expected_fence_kind(
    ctx: &DocumentContext<'_>,
    config: Option<&RuleConfig>,
) -> Option<FenceKind> {
    let configured = config.and_then(|config| config.properties.get("style"));
    match configured.map(String::as_str) {
        Some("backtick") => Some(FenceKind::Backtick),
        Some("tilde") => Some(FenceKind::Tilde),
        Some("consistent") | None => ctx.code_blocks().first().map(|block| block.fence),
        Some(_) => ctx.code_blocks().first().map(|block| block.fence),
    }
}

fn safe_fix(ctx: &DocumentContext<'_>, block: &BlockRange, expected: FenceKind) -> Option<String> {
    if block.start_line >= block.end_line {
        return None;
    }
    if !has_matching_fences(ctx, block) || has_inner_collision(ctx, block, expected) {
        return None;
    }
    let opening = &ctx.lines()[block.start_line];
    let closing = &ctx.lines()[block.end_line];
    let mut result = replace_fence_marker(opening.text, expected)?;
    result.push_str(&ctx.content()[opening.content_range.end..closing.content_range.start]);
    result.push_str(&replace_fence_marker(closing.text, expected)?);
    result.push_str(&ctx.content()[closing.content_range.end..block.range.end]);
    Some(result)
}

fn has_matching_fences(ctx: &DocumentContext<'_>, block: &BlockRange) -> bool {
    let opening = ctx.lines()[block.start_line].text.trim_start_matches(' ');
    let closing_line = ctx.lines()[block.end_line].text;
    let closing = closing_line.trim_start_matches(' ');
    let (source, target) = match block.fence {
        FenceKind::Backtick => ('`', '~'),
        FenceKind::Tilde => ('~', '`'),
    };
    let info = opening.trim_start_matches(source);
    let suffix = closing.trim_start_matches(source);
    let width = opening.len() - info.len();
    width >= MIN_FENCE_MARKER_LENGTH
        && closing_line.len() - closing.len() <= MAX_FENCE_INDENT
        && closing.len() - suffix.len() >= width
        && suffix.trim_matches([' ', '\t']).is_empty()
        && !info.starts_with(target)
        && !(target == '`' && info.contains('`'))
}

fn has_inner_collision(ctx: &DocumentContext<'_>, block: &BlockRange, expected: FenceKind) -> bool {
    let target = match expected {
        FenceKind::Backtick => "```",
        FenceKind::Tilde => "~~~",
    };
    ctx.lines()[block.start_line + 1..block.end_line]
        .iter()
        .any(|line| line.text.trim_start().starts_with(target))
}

fn line_fence_kind(line: &str) -> Option<FenceKind> {
    let trimmed = line.trim_start();
    if trimmed.starts_with("```") {
        Some(FenceKind::Backtick)
    } else if trimmed.starts_with("~~~") {
        Some(FenceKind::Tilde)
    } else {
        None
    }
}

fn replace_fence_marker(line: &str, expected: FenceKind) -> Option<String> {
    let prefix_len = line.len() - line.trim_start().len();
    let prefix = &line[..prefix_len];
    let trimmed = &line[prefix_len..];
    let source = match line_fence_kind(line)? {
        FenceKind::Backtick => b'`',
        FenceKind::Tilde => b'~',
    };
    let marker_len = trimmed.bytes().take_while(|byte| *byte == source).count();
    if marker_len < MIN_FENCE_MARKER_LENGTH {
        return None;
    }
    let target = match expected {
        FenceKind::Backtick => '`',
        FenceKind::Tilde => '~',
    };
    Some(format!(
        "{}{}{}",
        prefix,
        std::iter::repeat_n(target, marker_len).collect::<String>(),
        &trimmed[marker_len..]
    ))
}

#[cfg(test)]
mod tests;
