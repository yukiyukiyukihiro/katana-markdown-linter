use crate::rules::markdown::inline::normalize_label;
use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
use crate::rules::markdown::{
    DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule, OfficialRuleMeta,
};

/// MD054 / link-style — Link style.
pub struct LinkStyleRule;

impl ConfiguredRule for LinkStyleRule {
    const ID: &'static str = "MD054";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        if settings.read("collapsed", true)? {
            return Ok(Vec::new());
        }

        let allow_inline = settings.read("inline", true)?;
        let meta = self.official_meta().expect("always Some for MD054");
        Ok(collect_collapsed(ctx, allow_inline, &meta))
    }
}

fn collect_collapsed(
    ctx: &DocumentContext<'_>,
    allow_inline: bool,
    meta: &OfficialRuleMeta,
) -> Vec<MarkdownDiagnostic> {
    let mut diagnostics = Vec::new();
    for reference in ctx
        .inline_links()
        .iter()
        .filter(|link| link.kind.is_collapsed_reference())
    {
        let Some(label) = reference.effective_label() else {
            continue;
        };
        let Some(def) = ctx.references().get(&normalize_label(label)) else {
            continue;
        };
        let range = ctx.diagnostic_range(reference.full_range);
        diagnostics.push(collapsed_diagnostic(
            ctx,
            range,
            &ctx.content()[reference.full_range.start..reference.full_range.end - 2],
            inline_target(ctx, def, allow_inline),
            meta,
        ));
    }

    diagnostics
}

fn collapsed_diagnostic(
    ctx: &DocumentContext<'_>,
    range: crate::rules::markdown::DiagnosticRange,
    link_text: &str,
    destination: Option<&str>,
    meta: &OfficialRuleMeta,
) -> MarkdownDiagnostic {
    let fix_info = destination.map(|destination| crate::rules::markdown::types::DiagnosticFix {
        start_line: range.start_line,
        start_column: range.start_column,
        end_line: range.end_line,
        end_column: range.end_column,
        replacement: format!("{link_text}({destination})"),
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

fn inline_target<'a>(
    ctx: &DocumentContext<'a>,
    def: &crate::rules::markdown::ReferenceDefinition<'_>,
    allow_inline: bool,
) -> Option<&'a str> {
    if !allow_inline || def.full_range.end > ctx.lines()[def.line].content_range.end {
        return None;
    }
    let target =
        ctx.content()[def.label_range.end + 2..def.full_range.end].trim_matches([' ', '\t']);
    (!crate::rules::markdown::inline::is_escaped(target, target.len())).then_some(target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RuleConfig;
    use std::path::Path;

    #[test]
    fn fixes_collapsed_reference_to_inline_when_definition_exists() {
        let rule = LinkStyleRule;
        let config = RuleConfig {
            enabled: true,
            properties: [("collapsed".to_string(), "false".to_string())]
                .into_iter()
                .collect(),
        };
        let diagnostics = rule.evaluate_configured(
            Path::new("doc.md"),
            "[inline](target)\n[ref][]\n\n[ref]: https://example.com\n",
            Some(&config),
        );

        assert_eq!(diagnostics.len(), 1);
        let fix = diagnostics[0]
            .fix_info
            .as_ref()
            .expect("collapsed reference should be fixable");
        assert_eq!(fix.replacement, "[ref](https://example.com)");
    }

    #[test]
    fn default_config_allows_collapsed_references() {
        let rule = LinkStyleRule;
        let diagnostics = rule.evaluate(
            Path::new("doc.md"),
            "[inline](target)\n[ref][]\n\n[ref]: https://example.com\n",
        );

        assert!(diagnostics.is_empty());
    }
}
