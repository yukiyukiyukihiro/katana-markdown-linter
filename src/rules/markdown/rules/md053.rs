use crate::rules::markdown::inline::normalize_label;
use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{
    DiagnosticFix, DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule,
    ReferenceDefinition, SourceRange,
};
use std::collections::HashSet;

/// MD053 / link-definitions — Link definitions.
pub struct LinkDefinitionsRule;

impl ConfiguredRule for LinkDefinitionsRule {
    const ID: &'static str = "MD053";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD053");
        let definitions = ctx.references();
        if definitions.duplicates().next().is_none() {
            return Ok(Vec::new());
        }
        let ignored = settings
            .read("ignored_definitions", vec![String::from("//")])?
            .iter()
            .map(|label| normalize_label(label))
            .collect::<HashSet<_>>();
        Ok(definitions
            .duplicates()
            .filter(|definition| !ignored.contains(&normalize_label(definition.label)))
            .map(|definition| MarkdownDiagnostic {
                file: ctx.file_path().to_path_buf(),
                severity: DiagnosticSeverity::Warning,
                range: ctx.diagnostic_range(definition.full_range),
                message: meta.description.to_string(),
                rule_id: meta.code.to_string(),
                official_meta: Some(meta.clone()),
                fix_info: removal(ctx, definition),
            })
            .collect())
    }
}

fn removal(
    ctx: &DocumentContext<'_>,
    definition: &ReferenceDefinition<'_>,
) -> Option<DiagnosticFix> {
    let start = &ctx.lines()[definition.line];
    let end = &ctx.lines()[ctx.offset_to_position(definition.full_range.end - 1).0 - 1];
    let span = ctx.diagnostic_range(SourceRange {
        start: start.full_range.start,
        end: end.full_range.end,
    });
    /* WHY: 引用やリストの記号は定義と一緒に削除できない。 */
    let prefix = &ctx.content()[start.full_range.start..definition.full_range.start];
    prefix.trim().is_empty().then_some(DiagnosticFix {
        start_line: span.start_line,
        start_column: span.start_column,
        end_line: span.end_line,
        end_column: span.end_column,
        replacement: String::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn fixes_duplicate_link_definition_by_removing_later_definition() {
        let rule = LinkDefinitionsRule;
        let diagnostics = rule.evaluate(
            Path::new("doc.md"),
            "[one]: https://example.com/1\n[one]: https://example.com/2\nText\n",
        );

        assert_eq!(diagnostics.len(), 1);
        let fix = diagnostics[0]
            .fix_info
            .as_ref()
            .expect("duplicate link definition should be fixable");
        assert_eq!(fix.start_line, 2);
        assert_eq!(fix.end_line, 3);
        assert_eq!(fix.replacement, "");
    }
}
