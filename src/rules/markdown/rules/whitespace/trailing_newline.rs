use crate::rules::markdown::{
    DiagnosticRange, DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule,
    OfficialRuleMeta, RuleConfig, RuleParityStatus,
};
use std::path::Path;

pub struct SingleTrailingNewlineRule;

impl MarkdownRule for SingleTrailingNewlineRule {
    fn id(&self) -> &'static str {
        "MD047"
    }

    fn official_meta(&self) -> Option<OfficialRuleMeta> {
        Some(OfficialRuleMeta {
            code: "MD047",
            title: "single-trailing-newline",
            description: "Files should end with a single newline character.",
            docs_url: "https://github.com/DavidAnson/markdownlint/blob/main/doc/md047.md",
            aliases: &["single-trailing-newline"],
            parity: RuleParityStatus::Official,
            is_fixable: true,
            properties: &[],
        })
    }

    fn evaluate(&self, file_path: &Path, content: &str) -> Vec<MarkdownDiagnostic> {
        self.evaluate_context(&DocumentContext::new(file_path, content), None)
    }

    fn evaluate_context(
        &self,
        ctx: &DocumentContext<'_>,
        _config: Option<&RuleConfig>,
    ) -> Vec<MarkdownDiagnostic> {
        let content = ctx.content();
        if content.is_empty() || content.ends_with('\n') || ctx.literal_content_at_eof() {
            return Vec::new();
        }
        let meta = self.official_meta().expect("always Some for MD047");
        let line_count = content.lines().count();
        let end_column = content.lines().last().map_or(1, |line| line.len() + 1);
        vec![MarkdownDiagnostic {
            file: ctx.file_path().to_path_buf(),
            severity: DiagnosticSeverity::Warning,
            range: DiagnosticRange {
                start_line: line_count,
                start_column: 1,
                end_line: line_count,
                end_column: 1,
            },
            message: meta.description.to_string(),
            rule_id: meta.code.to_string(),
            official_meta: Some(meta),
            fix_info: Some(crate::rules::markdown::types::DiagnosticFix {
                start_line: line_count,
                start_column: end_column,
                end_line: line_count,
                end_column,
                replacement: "\n".to_string(),
            }),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_empty_and_newline_terminated_documents() {
        let rule = SingleTrailingNewlineRule;
        assert!(rule.evaluate(Path::new("doc.md"), "").is_empty());
        assert!(rule.evaluate(Path::new("doc.md"), "text\n").is_empty());
    }

    #[test]
    fn reports_missing_final_newline_with_fix() {
        let diagnostics = SingleTrailingNewlineRule.evaluate(Path::new("doc.md"), "text");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].rule_id, "MD047");
        assert_eq!(diagnostics[0].fix_info.as_ref().unwrap().replacement, "\n");
    }
}
