use katana_markdown_linter::{LintOptions, LintResult, MarkdownLinter};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Debug, Deserialize)]
struct GoldenBaseline {
    schema_version: u64,
    upstream_source: String,
    cases: Vec<GoldenCase>,
}

#[derive(Debug, Deserialize)]
struct GoldenCase {
    rule_id: String,
    fixture: String,
    source: String,
    expected: Vec<NormalizedDiagnostic>,
    expected_fixed_output: Option<String>,
    options: Option<serde_json::Map<String, serde_json::Value>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
struct NormalizedDiagnostic {
    rule_id: String,
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
    fixable: bool,
}

#[derive(Debug, Deserialize)]
struct KnownDeltaFile {
    schema_version: u64,
    deltas: Vec<KnownDelta>,
}

#[derive(Debug, Deserialize)]
struct KnownDelta {
    rule_id: String,
    fixture: String,
    reason: String,
    resolution: String,
}

fn baseline() -> GoldenBaseline {
    serde_json::from_str(include_str!("fixtures/upstream-golden-baseline.json"))
        .expect("golden baseline should parse")
}

fn known_deltas() -> KnownDeltaFile {
    serde_json::from_str(include_str!("fixtures/upstream-golden-known-deltas.json"))
        .expect("known delta file should parse")
}

#[test]
fn deterministic_golden_diagnostics_match_locked_upstream_baseline() {
    let baseline = baseline();
    assert_eq!(baseline.schema_version, 1);
    assert!(!baseline.upstream_source.trim().is_empty());
    let deltas = known_deltas();

    for case in baseline.cases {
        let actual = normalize_for_rule(
            &case.rule_id,
            MarkdownLinter::lint(&case.source, &case.lint_options()).expect("lint should run"),
        );
        let failure = compare_case(&case, &actual, &deltas);
        assert!(failure.is_none(), "{}", failure.unwrap_or_default());
    }
}

#[test]
fn deterministic_golden_fix_outputs_match_locked_upstream_baseline() {
    for case in baseline().cases {
        let options = case.lint_options();
        let Some(expected) = case
            .expected_fixed_output
            .as_ref()
            .or(case.options.as_ref().map(|_| &case.source))
        else {
            continue;
        };
        let actual = MarkdownLinter::fix(&case.source, &options).expect("fix should run");
        assert_eq!(
            &actual.content, expected,
            "{} / {} fixed output differed",
            case.rule_id, case.fixture
        );
        assert_eq!(
            MarkdownLinter::fix(&actual.content, &options)
                .unwrap()
                .content,
            actual.content,
            "unstable fix for {}",
            case.fixture
        );
    }
}

#[test]
fn upstream_reference_and_table_examples_cover_both_outcomes() {
    let baseline = baseline();
    for id in ["MD052", "MD053", "MD054", "MD060"] {
        let cases: Vec<_> = baseline
            .cases
            .iter()
            .filter(|case| case.rule_id == id && case.options.is_some())
            .collect();
        assert!(cases.iter().any(|case| case.expected.is_empty()), "{id}");
        assert!(cases.iter().any(|case| !case.expected.is_empty()), "{id}");
        if id != "MD052" {
            assert!(
                cases
                    .iter()
                    .any(|case| case.expected_fixed_output.is_some()),
                "{id}"
            );
        }
    }
}

#[test]
fn known_delta_entries_require_reason_and_resolution() {
    let deltas = known_deltas();
    assert_eq!(deltas.schema_version, 1);
    for delta in deltas.deltas {
        assert!(
            !delta.rule_id.trim().is_empty(),
            "delta rule_id is required"
        );
        assert!(
            !delta.fixture.trim().is_empty(),
            "delta fixture is required"
        );
        assert!(!delta.reason.trim().is_empty(), "delta reason is required");
        assert!(
            !delta.resolution.trim().is_empty(),
            "delta resolution is required"
        );
    }
}

#[test]
fn unknown_delta_failure_reports_rule_fixture_expected_and_actual() {
    let case = GoldenCase {
        rule_id: "MD999".to_string(),
        fixture: "synthetic".to_string(),
        source: String::new(),
        expected: vec![NormalizedDiagnostic {
            rule_id: "MD999".to_string(),
            line: 1,
            column: 1,
            end_line: 1,
            end_column: 1,
            fixable: false,
        }],
        expected_fixed_output: None,
        options: None,
    };
    let deltas = KnownDeltaFile {
        schema_version: 1,
        deltas: Vec::new(),
    };
    let message = compare_case(&case, &[], &deltas).expect("delta should be unknown");
    assert!(message.contains("MD999"));
    assert!(message.contains("synthetic"));
    assert!(message.contains("expected="));
    assert!(message.contains("actual="));
}

#[test]
fn golden_cases_reference_fixture_matrix_rules() {
    let matrix: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/rule-fixture-matrix.json"))
            .expect("fixture matrix should parse");
    let matrix_ids = matrix["rules"]
        .as_array()
        .expect("rules should be an array")
        .iter()
        .filter_map(|rule| rule["rule_id"].as_str())
        .collect::<BTreeSet<_>>();

    for case in baseline().cases {
        assert!(
            matrix_ids.contains(case.rule_id.as_str()),
            "{} / {} is not represented in the fixture matrix",
            case.rule_id,
            case.fixture
        );
    }
}

#[path = "upstream_golden_comparison/compare.rs"]
mod compare;
use compare::{compare_case, normalize_for_rule};
