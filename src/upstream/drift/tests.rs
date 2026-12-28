use super::compare;
use super::report;
use super::{DriftItem, DriftReport, DriftSummary, DriftType};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[test]
fn renders_markdown_summary() {
    let report = DriftReport {
        upstream_source: "test".to_string(),
        summary: DriftSummary {
            upstream_rules: 1,
            local_rules: 0,
            missing: 1,
            ..DriftSummary::default()
        },
        items: vec![DriftItem {
            rule_id: "MD999".to_string(),
            drift_type: DriftType::MissingLocalRule,
            message: "missing".to_string(),
        }],
    };

    let markdown = report::render_markdown_summary(&report);
    assert_eq!(
        markdown,
        concat!(
            "# Upstream Drift Report\n\n",
            "- upstream rules: 1\n- local rules: 0\n- missing: 1\n- removed: 0\n",
            "- deprecated: 0\n- mismatches: 0\n- unknown_needs_review: 0\n\n",
            "| Rule | Type | Message |\n| --- | --- | --- |\n",
            "| MD999 | MissingLocalRule | missing |\n",
        )
    );
}
#[test]
fn writes_json_and_markdown_reports() {
    let report = DriftReport {
        upstream_source: "test".to_string(),
        summary: DriftSummary::default(),
        items: Vec::new(),
    };
    let dir = std::env::temp_dir().join(format!(
        "katana-markdown-linter-drift-report-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);

    report::write_report_files(&report, &dir).expect("report files should be written");

    assert!(dir.join("upstream-drift.json").exists());
    assert!(dir.join("upstream-drift.md").exists());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn reports_write_errors_with_target_paths() {
    let report = DriftReport {
        upstream_source: "test".to_string(),
        summary: DriftSummary::default(),
        items: Vec::new(),
    };
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-directory");
    fs::write(&file, "").unwrap();
    assert!(report::write_report_files(&report, &file)
        .unwrap_err()
        .contains("not-a-directory"));
    fs::create_dir(dir.path().join("upstream-drift.json")).unwrap();
    assert!(report::write_report_files(&report, dir.path()).is_err());
    fs::remove_dir(dir.path().join("upstream-drift.json")).unwrap();
    fs::create_dir(dir.path().join("upstream-drift.md")).unwrap();
    assert!(report::write_report_files(&report, dir.path()).is_err());
}

#[test]
#[ignore = "requires KML_UPSTREAM_MARKDOWNLINT_DOC_DIR pointing at DavidAnson/markdownlint/doc"]
fn upstream_default_branch_drift_has_no_unknown_items() {
    let doc_dir = std::env::var("KML_UPSTREAM_MARKDOWNLINT_DOC_DIR")
        .expect("KML_UPSTREAM_MARKDOWNLINT_DOC_DIR must be set");
    let catalog =
        crate::upstream::UpstreamDocumentService::load_catalog_from_dir(Path::new(&doc_dir))
            .expect("catalog should load");
    let drift_report = compare::compare_with_local(&catalog);
    report::assert_no_unknown_drift(&drift_report, &report::known_current_drift_allowlist());
}

#[test]
fn compares_missing_properties_and_unknown_drift() {
    let report = comparison_report();
    assert_property_drift(&report);
    assert!(report.summary.mismatches > 0);
}

fn comparison_report() -> crate::upstream::DriftReport {
    let rules = [
        "# `MD007` - Deliberately different description\n\nParameters:\n- `indent`: Indent (`string`, default `9`)\n- `ghost`: Extra (`boolean`, default `true`)\n- `start_indented`: Start (`boolean`, default `false`)\n",
        "# `MD999` - Unknown rule\n",
    ];
    let catalog = crate::upstream::UpstreamCatalog {
        source: "test".to_string(),
        rules: rules
            .into_iter()
            .map(|source| {
                crate::upstream::UpstreamDocumentService::parse_rule_document(source).unwrap()
            })
            .collect(),
    };
    compare::compare_with_local(&catalog)
}

fn assert_property_drift(report: &crate::upstream::DriftReport) {
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::MissingLocalRule));
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::RemovedUpstreamRule));
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::PropertyMissingLocal));
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::PropertyMissingUpstream));
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::PropertyTypeMismatch));
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::PropertyDefaultMismatch));
    assert!(report
        .items
        .iter()
        .any(|item| item.drift_type == DriftType::SummaryMismatch));
}

#[test]
fn unknown_drift_is_rejected_and_allowlist_is_nonempty() {
    let report = comparison_report();
    let panic =
        std::panic::catch_unwind(|| report::assert_no_unknown_drift(&report, &BTreeSet::new()));
    assert!(panic.is_err());
    assert!(!report::known_current_drift_allowlist().is_empty());
}

#[test]
fn service_wrappers_delegate_to_drift_implementation() {
    let catalog = crate::upstream::UpstreamCatalog {
        source: "test".to_string(),
        rules: Vec::new(),
    };
    let report = crate::upstream::DriftService::compare_with_local(&catalog);
    assert!(report.summary.local_rules > 0);
    assert!(crate::upstream::DriftService::render_markdown_summary(&report).contains("Upstream"));
    let dir = tempfile::tempdir().unwrap();
    crate::upstream::DriftService::write_report_files(&report, dir.path()).unwrap();
    assert!(!crate::upstream::DriftService::known_current_drift_allowlist().is_empty());
    let clean = crate::upstream::DriftReport {
        upstream_source: "test".to_string(),
        summary: crate::upstream::DriftSummary::default(),
        items: Vec::new(),
    };
    crate::upstream::DriftService::assert_no_unknown_drift(&clean, &BTreeSet::new());
}

#[test]
fn covers_all_property_type_names() {
    use crate::rules::markdown::RulePropertyType;
    assert_eq!(
        super::metadata::property_type_name(RulePropertyType::Boolean),
        "boolean"
    );
    assert_eq!(
        super::metadata::property_type_name(RulePropertyType::Number),
        "integer"
    );
    assert_eq!(
        super::metadata::property_type_name(RulePropertyType::NumberOrNumberArray),
        "integer|integer[]"
    );
    assert_eq!(
        super::metadata::property_type_name(RulePropertyType::String),
        "string"
    );
    assert_eq!(
        super::metadata::property_type_name(RulePropertyType::StringArray),
        "array"
    );
    assert_eq!(
        super::metadata::property_type_name(RulePropertyType::Enum(&["a"])),
        "string"
    );
}
