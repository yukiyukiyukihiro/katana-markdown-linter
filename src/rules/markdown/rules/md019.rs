use crate::rules::markdown::document::atx_prefix;
use crate::rules::markdown::helpers::RuleHelpers;
use crate::rules::markdown::{
    DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule, OfficialRuleMeta,
    RuleConfig,
};
use std::path::Path;

/// MD019 / no-multiple-space-atx — Multiple spaces after hash on ATX heading.
pub struct NoMultipleSpaceAtxRule;

impl MarkdownRule for NoMultipleSpaceAtxRule {
    fn id(&self) -> &'static str {
        "MD019"
    }

    fn official_meta(&self) -> Option<OfficialRuleMeta> {
        crate::rules::markdown::catalog::get_official_meta("MD019")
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
        let meta = self.official_meta().expect("always Some for MD019");
        let mut diagnostics = Vec::new();
        for (i, line) in ctx.lines().iter().enumerate() {
            if ctx.is_literal_block_line(i) {
                continue;
            }
            let line = line.text;
            let Some((indent, hash_count, spaces)) = multiple_space_heading(line) else {
                continue;
            };
            let fix = crate::rules::markdown::types::DiagnosticFix {
                start_line: i + 1,
                start_column: indent + hash_count + 1,
                end_line: i + 1,
                end_column: indent + hash_count + spaces + 1,
                replacement: " ".to_string(),
            };
            RuleHelpers::push_diag_with_fix(
                &mut diagnostics,
                ctx.file_path(),
                i,
                line,
                &meta,
                DiagnosticSeverity::Warning,
                Some(fix),
            );
        }
        diagnostics
    }
}

fn multiple_space_heading(line: &str) -> Option<(usize, usize, usize)> {
    let (indent, hash_count) = atx_prefix(line)?;
    let spaces = line[indent + hash_count..]
        .bytes()
        .take_while(|byte| *byte == b' ')
        .count();
    (spaces > 1).then_some((indent, hash_count, spaces))
}
