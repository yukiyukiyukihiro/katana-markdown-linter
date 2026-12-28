use super::{GoldenCase, KnownDeltaFile, LintOptions, LintResult, NormalizedDiagnostic};
use katana_markdown_linter::MarkdownLintConfig;

impl GoldenCase {
    pub(super) fn lint_options(&self) -> LintOptions {
        let Some(mut options) = self.options.clone() else {
            return LintOptions::default();
        };
        options.insert("enabled".to_owned(), true.into());
        MarkdownLintConfig {
            raw: serde_json::json!({"default": false, (self.rule_id.as_str()): options}),
        }
        .validated_lint_options()
        .unwrap_or_else(|err| panic!("invalid config for {}: {err}", self.fixture))
    }
}

pub(super) fn normalize_for_rule(
    rule_id: &str,
    diagnostics: Vec<LintResult>,
) -> Vec<NormalizedDiagnostic> {
    diagnostics
        .into_iter()
        .filter(|diagnostic| diagnostic.rule_id == rule_id)
        .map(|diagnostic| NormalizedDiagnostic {
            rule_id: diagnostic.rule_id,
            line: diagnostic.line,
            column: diagnostic.column,
            end_line: diagnostic.end_line,
            end_column: diagnostic.end_column,
            fixable: diagnostic.fix.is_some(),
        })
        .collect()
}

pub(super) fn compare_case(
    case: &GoldenCase,
    actual: &[NormalizedDiagnostic],
    deltas: &KnownDeltaFile,
) -> Option<String> {
    if case.expected == actual {
        return None;
    }
    if deltas
        .deltas
        .iter()
        .any(|delta| delta.rule_id == case.rule_id && delta.fixture == case.fixture)
    {
        return None;
    }
    Some(format!(
        "{} / {} golden delta: expected={:?} actual={:?}",
        case.rule_id, case.fixture, case.expected, actual
    ))
}
