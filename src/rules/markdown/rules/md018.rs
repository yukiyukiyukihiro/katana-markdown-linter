use crate::rules::markdown::document::atx_prefix;
use crate::rules::markdown::helpers::RuleHelpers;
use crate::rules::markdown::{
    DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule, OfficialRuleMeta,
    RuleConfig,
};
use std::path::Path;

/// MD018 / no-missing-space-atx — No space after hash on ATX heading.
pub struct NoMissingSpaceAtxRule;

impl MarkdownRule for NoMissingSpaceAtxRule {
    fn id(&self) -> &'static str {
        "MD018"
    }

    fn official_meta(&self) -> Option<OfficialRuleMeta> {
        crate::rules::markdown::catalog::get_official_meta("MD018")
    }

    fn evaluate(&self, file_path: &Path, content: &str) -> Vec<MarkdownDiagnostic> {
        let ctx = DocumentContext::new(file_path, content);
        self.evaluate_context(&ctx, None)
    }

    fn evaluate_context(
        &self,
        ctx: &DocumentContext<'_>,
        _config: Option<&RuleConfig>,
    ) -> Vec<MarkdownDiagnostic> {
        let meta = self.official_meta().expect("always Some for MD018");
        let mut diagnostics = Vec::new();
        for (i, line) in ctx.lines().iter().enumerate() {
            if ctx.is_literal_block_line(i) {
                continue;
            }
            let line = line.text;
            if let Some(column) = missing_space_column(line) {
                let fix = crate::rules::markdown::types::DiagnosticFix {
                    start_line: i + 1,
                    start_column: column,
                    end_line: i + 1,
                    end_column: column,
                    replacement: " ".to_string(),
                };
                RuleHelpers::push_diag_with_fix(
                    &mut diagnostics,
                    ctx.file_path(),
                    i,
                    line,
                    &meta,
                    DiagnosticSeverity::Error,
                    Some(fix),
                );
            }
        }
        diagnostics
    }
}

fn missing_space_column(line: &str) -> Option<usize> {
    let (indent, hash_count) = atx_prefix(line)?;
    let offset = indent + hash_count;
    (!matches!(line.as_bytes().get(offset)?, b' ' | b'\t')).then_some(offset + 1)
}
