use crate::rules::markdown::settings::{ConfiguredRule, Evaluation, Settings};
mod shortcut;

use self::shortcut::shortcut_references;
use crate::rules::markdown::document::SourceRange;
use crate::rules::markdown::inline::{normalize_label, ReferenceIndex};
use crate::rules::markdown::{
    DiagnosticSeverity, DocumentContext, MarkdownDiagnostic, MarkdownRule, OfficialRuleMeta,
};
use std::collections::HashSet;

/// MD052 / reference-links-images — Reference links and images.
pub struct ReferenceLinksImagesRule;

impl ConfiguredRule for ReferenceLinksImagesRule {
    const ID: &'static str = "MD052";

    fn check(&self, ctx: &DocumentContext<'_>, settings: Settings<'_>) -> Evaluation {
        let meta = self.official_meta().expect("always Some for MD052");
        let definitions = ctx.references();
        let ignored_labels = ignored_labels(&settings)?;
        let include_shortcut = settings.read("shortcut_syntax", false)?;
        let mut diagnostics = Vec::new();
        for link in ctx.inline_links() {
            if !link.kind.is_reference() || link.full_range.start < ctx.body_start() {
                continue;
            }
            if link
                .effective_label()
                .is_some_and(|label| should_report_label(label, definitions, &ignored_labels))
            {
                diagnostics.push(diagnostic_for_range(ctx, &meta, link.full_range));
            }
        }
        if include_shortcut {
            for shortcut in shortcut_references(ctx) {
                if should_report_label(shortcut.label, definitions, &ignored_labels) {
                    diagnostics.push(diagnostic_for_range(ctx, &meta, shortcut.range));
                }
            }
        }
        Ok(diagnostics)
    }
}

fn ignored_labels(settings: &Settings<'_>) -> Result<HashSet<String>, crate::Error> {
    let labels = settings.read("ignored_labels", vec![String::from("x")])?;
    Ok(labels
        .into_iter()
        .map(|label| normalize_label(&label))
        .collect())
}

fn should_report_label(
    label: &str,
    definitions: &ReferenceIndex<'_>,
    ignored_labels: &HashSet<String>,
) -> bool {
    let normalized = normalize_label(label);
    !normalized.is_empty()
        && definitions.get(&normalized).is_none()
        && !ignored_labels.contains(&normalized)
}

fn diagnostic_for_range(
    ctx: &DocumentContext<'_>,
    meta: &OfficialRuleMeta,
    source_range: SourceRange,
) -> MarkdownDiagnostic {
    MarkdownDiagnostic {
        file: ctx.file_path().to_path_buf(),
        severity: DiagnosticSeverity::Warning,
        range: ctx.diagnostic_range(source_range),
        message: meta.description.to_string(),
        rule_id: meta.code.to_string(),
        official_meta: Some(meta.clone()),
        fix_info: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn reports_collapsed_reference_links_and_images() {
        let rule = ReferenceLinksImagesRule;
        let diagnostics = rule.evaluate(Path::new("doc.md"), "[ref][] and ![alt][]\n");

        assert_eq!(diagnostics.len(), 2);
        assert!(diagnostics
            .iter()
            .all(|diagnostic| diagnostic.rule_id == "MD052"));
    }

    #[test]
    fn ignores_full_references_and_code_spans() {
        let rule = ReferenceLinksImagesRule;
        let content = concat!(
            "[ref][label] and ![alt][image]\n",
            "`[ref][]`\n\n",
            "[label]: https://example.com\n",
            "[image]: https://example.org/image.png\n",
        );
        let diagnostics = rule.evaluate(Path::new("doc.md"), content);

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn reports_missing_full_references() {
        let rule = ReferenceLinksImagesRule;
        let diagnostics = rule.evaluate(Path::new("doc.md"), "[ref][missing]\n");

        assert_eq!(diagnostics.len(), 1);
        assert!(diagnostics[0].fix_info.is_none());
    }

    #[test]
    fn ignores_defined_collapsed_reference() {
        let rule = ReferenceLinksImagesRule;
        let diagnostics = rule.evaluate(
            Path::new("doc.md"),
            "[ref][]\n\n[ref]: https://example.com\n",
        );

        assert!(diagnostics.is_empty());
    }

    #[test]
    fn is_not_fixable_in_catalog() {
        let rule = ReferenceLinksImagesRule;
        let meta = rule.official_meta().expect("meta must be Some");
        assert!(!meta.is_fixable, "MD052 must not advertise a safe fix");
    }

    #[test]
    fn reports_shortcut_reference_outside_code_and_html() {
        let content = "[missing]\n\n`[inline]`\n\n<!-- [hidden] -->\n";
        let ctx = DocumentContext::new(Path::new("doc.md"), content);
        let config = crate::RuleConfig {
            enabled: true,
            properties: [("shortcut_syntax".to_owned(), "true".to_owned())].into(),
        };
        let rule = ReferenceLinksImagesRule;
        assert!(rule.evaluate(Path::new("doc.md"), content).is_empty());
        let diagnostics = rule.evaluate_context(&ctx, Some(&config));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].range.start_line, 1);
    }

    #[test]
    fn ignores_changelog_version_headings_and_nested_shortcuts() {
        let rule = ReferenceLinksImagesRule;
        let content = "## [v1.2.3] - Release\n\n[outer [inner]]\n";
        let diagnostics = rule.evaluate(Path::new("doc.md"), content);
        assert!(diagnostics.is_empty());
    }
}
