use super::super::report;
use super::super::{RuleFixtureEntry, RuleFixtureMatrix, RuleFixtureMatrixSummary};
use crate::upstream::{UpstreamCatalog, UpstreamDocumentService};

#[test]
fn config_literal_fallbacks_are_generated() {
    let rule = UpstreamDocumentService::parse_rule_document(
        "# `MD999` - Literals\n\nParameters:\n- `boolean`: Boolean (`boolean`, default `true`)\n- `boolean_fallback`: Boolean (`boolean`)\n- `integer`: Integer (`number`)\n- `array`: Array (`string[]`)\n- `text`: Text (`string`, default `plain`)\n- `other`: Other (custom)\n- `quoted`: Quoted (`string`, default \"already\")\n",
    ).unwrap();
    let entry = super::super::entry::rule_fixture_entry(&rule);
    let sources = entry
        .config_valid
        .iter()
        .map(|case| case.source.as_str())
        .collect::<Vec<_>>();
    for expected in [
        "\"boolean\": true",
        "\"boolean_fallback\": true",
        "\"integer\": 1",
        "\"array\": []",
        "\"text\": \"plain\"",
    ] {
        assert!(
            sources.iter().any(|source| source.contains(expected)),
            "missing {expected}"
        );
    }
}

#[test]
fn fixture_report_write_errors_and_unknown_fixable_are_covered() {
    let rule = UpstreamDocumentService::parse_rule_document(
        "# `MD999` - Example\n\nParameters:\n- `enabled`: Enabled (`boolean`, default `true`)\n\n```markdown\nok\n```\n",
    ).unwrap();
    let matrix = super::super::build::build_fixture_matrix(&UpstreamCatalog {
        source: "test".into(),
        rules: vec![
            rule,
            UpstreamDocumentService::parse_rule_document("# `MD001` - First\n").unwrap(),
        ],
    });
    assert_eq!(matrix.rules[0].rule_id, "MD001");
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-directory");
    std::fs::write(&file, "").unwrap();
    assert!(report::write_fixture_matrix_files(&matrix, &file)
        .unwrap_err()
        .contains("not-a-directory"));
    std::fs::create_dir(dir.path().join("rule-fixture-matrix.json")).unwrap();
    assert!(report::write_fixture_matrix_files(&matrix, dir.path()).is_err());
    std::fs::remove_dir(dir.path().join("rule-fixture-matrix.json")).unwrap();
    std::fs::create_dir(dir.path().join("rule-fixture-matrix.md")).unwrap();
    assert!(report::write_fixture_matrix_files(&matrix, dir.path()).is_err());
    let unknown = RuleFixtureMatrix {
        upstream_source: "test".into(),
        summary: RuleFixtureMatrixSummary::default(),
        rules: vec![RuleFixtureEntry {
            rule_id: "MD000".into(),
            aliases: Vec::new(),
            tags: Vec::new(),
            parameters: Vec::new(),
            fixable: Some(true),
            check_pass: Vec::new(),
            check_fail: Vec::new(),
            fix: Vec::new(),
            config_valid: Vec::new(),
            config_invalid: Vec::new(),
            edge: Vec::new(),
            manual_required: Vec::new(),
        }],
    };
    assert!(report::render_fixture_matrix_summary(&unknown).contains("true"));
}
