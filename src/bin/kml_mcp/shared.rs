use crate::model::{Diagnostic, RuleMetadata};
use katana_markdown_linter::{LintResult, Locale, RuleCatalogService};

pub(super) fn request_locale(locale: Option<&str>) -> Locale {
    locale
        .map(katana_markdown_linter::LocaleService::resolve_code)
        .unwrap_or(Locale::En)
}

pub(super) fn diagnostics(results: Vec<LintResult>, locale: Locale) -> Vec<Diagnostic> {
    results
        .into_iter()
        .map(|result| Diagnostic::from_result(result, locale))
        .collect()
}

pub(super) fn catalog_rules(locale: Locale) -> Vec<RuleMetadata> {
    let catalog = RuleCatalogService::rule_catalog();
    catalog_entries(catalog, locale)
}

fn catalog_entries(
    catalog: katana_markdown_linter::catalog::RuleCatalog,
    locale: Locale,
) -> Vec<RuleMetadata> {
    catalog
        .active
        .into_iter()
        .map(|rule| RuleMetadata::from_entry(rule, "active", locale))
        .chain(
            catalog
                .deprecated
                .into_iter()
                .map(|rule| RuleMetadata::from_entry(rule, "deprecated", locale)),
        )
        .chain(
            catalog
                .removed
                .into_iter()
                .map(|rule| RuleMetadata::from_entry(rule, "removed", locale)),
        )
        .collect()
}

pub(super) fn error_message(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tool_errors_keep_the_engine_message() {
        let err = katana_markdown_linter::Error::new("unable to evaluate rule");
        assert_eq!(error_message(err), "unable to evaluate rule");
    }

    #[test]
    fn inactive_rules_keep_their_lifecycle_and_order() {
        let mut catalog = RuleCatalogService::rule_catalog();
        catalog.removed.push(catalog.active.pop().unwrap());
        catalog.deprecated.push(catalog.active.pop().unwrap());
        let rows = catalog_entries(catalog, Locale::En);
        assert_eq!(rows[0].lifecycle, "active");
        assert_eq!(rows[rows.len() - 2].lifecycle, "deprecated");
        assert_eq!(rows.last().unwrap().lifecycle, "removed");
    }
}
