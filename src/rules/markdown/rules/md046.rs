use crate::rules::markdown::{
    DiagnosticFix, DiagnosticSeverity, DocumentContext, LineInfo, MarkdownDiagnostic, MarkdownRule,
    OfficialRuleMeta, RuleConfig, SourceRange,
};
use std::path::Path;

const INDENTED_CODE_PREFIX: &str = "    ";
const MIN_FENCE_WIDTH: usize = 3;

/// MD046 / code-block-style — Code block style.
pub struct CodeBlockStyleRule;

impl MarkdownRule for CodeBlockStyleRule {
    fn id(&self) -> &'static str {
        "MD046"
    }

    fn official_meta(&self) -> Option<OfficialRuleMeta> {
        crate::rules::markdown::catalog::get_official_meta("MD046")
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
        let meta = self.official_meta().expect("always Some for MD046");

        let style = config
            .and_then(|c| c.properties.get("style"))
            .map(String::as_str);
        let first_indented = ctx.indented_blocks().first().is_some_and(|indented| {
            ctx.code_blocks()
                .first()
                .is_none_or(|fence| indented.start < fence.range.start)
        });
        if style == Some("indented") || (style != Some("fenced") && first_indented) {
            return ctx
                .code_blocks()
                .iter()
                .map(|block| code_block_diagnostic(ctx, &meta, block.range, None))
                .collect();
        }
        ctx.indented_blocks()
            .iter()
            .map(|&block| indented_diagnostic(ctx, &meta, block))
            .collect()
    }
}

fn indented_diagnostic(
    ctx: &DocumentContext<'_>,
    meta: &OfficialRuleMeta,
    block: SourceRange,
) -> MarkdownDiagnostic {
    let (start, column) = ctx.offset_to_position(block.start);
    let end = ctx.offset_to_position(block.end - 1).0;
    let lines = &ctx.lines()[start - 1..end];
    let range = SourceRange {
        start: lines[0].content_range.start,
        end: lines[lines.len() - 1].content_range.end,
    };
    /* WHY: コンテナの字下げやタブを削るとブロックの所属が変わる。 */
    let replacement = (column == INDENTED_CODE_PREFIX.len() + 1)
        .then(|| build_fenced_replacement(ctx, lines))
        .flatten();
    code_block_diagnostic(ctx, meta, range, replacement)
}

fn code_block_diagnostic(
    ctx: &DocumentContext<'_>,
    meta: &OfficialRuleMeta,
    source: SourceRange,
    replacement: Option<String>,
) -> MarkdownDiagnostic {
    let range = ctx.diagnostic_range(source);
    let fix_info = replacement.map(|replacement| DiagnosticFix {
        start_line: range.start_line,
        start_column: range.start_column,
        end_line: range.end_line,
        end_column: range.end_column,
        replacement,
    });
    MarkdownDiagnostic {
        file: ctx.file_path().to_path_buf(),
        severity: DiagnosticSeverity::Warning,
        range,
        message: meta.description.to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta.clone()),
        fix_info,
    }
}

fn build_fenced_replacement(ctx: &DocumentContext<'_>, lines: &[LineInfo<'_>]) -> Option<String> {
    let newline = |line: &LineInfo<'_>| {
        let ending = &ctx.content()[line.content_range.end..line.full_range.end];
        if ending.is_empty() {
            "\n"
        } else {
            ending
        }
    };
    let mut width = MIN_FENCE_WIDTH;
    let mut body = String::new();
    for line in lines {
        let text = line
            .text
            .strip_prefix(INDENTED_CODE_PREFIX)
            .or_else(|| line.text.bytes().all(|b| b == b' ').then_some(""))?;
        let run = text.trim_start().bytes().take_while(|&b| b == b'`').count();
        width = width.max(run + 1);
        body.push_str(text);
        body.push_str(newline(line));
    }
    let fence = "`".repeat(width);
    Some(format!("{fence}{}{body}{fence}", newline(&lines[0])))
}

#[cfg(test)]
mod tests;
