use super::*;
use crate::upstream::document::{UpstreamRuleDocument, UpstreamRuleProperty};

#[test]
fn summarizes_all_nonstandard_drift_categories() {
    let items = [
        DriftItem {
            rule_id: "a".into(),
            drift_type: DriftType::DeprecatedUpstreamRule,
            message: String::new(),
        },
        DriftItem {
            rule_id: "b".into(),
            drift_type: DriftType::UnknownNeedsReview,
            message: String::new(),
        },
    ];
    let summary = summarize_items(2, 3, &items);
    assert_eq!(summary.deprecated, 1);
    assert_eq!(summary.unknown_needs_review, 1);
}

#[test]
fn compares_nullable_property_without_a_default() {
    let local = local_rule_map();
    let meta = local.get("MD043").unwrap();
    let property = meta
        .properties
        .iter()
        .find(|property| property.key == "headings")
        .unwrap();
    let upstream = nullable_rule_document();
    let upstream_property = UpstreamRuleProperty {
        key: "headings".into(),
        value_type: "string[]|null".into(),
        default_value: None,
        values: Vec::new(),
    };
    let mut items = Vec::new();
    compare_property(
        &upstream,
        "headings",
        &upstream_property,
        property,
        &mut items,
    );
    assert!(items.is_empty());
}

fn nullable_rule_document() -> UpstreamRuleDocument {
    UpstreamRuleDocument {
        id: "MD043".into(),
        summary: String::new(),
        name: String::new(),
        tags: Vec::new(),
        aliases: Vec::new(),
        properties: Vec::new(),
        examples: Vec::new(),
        fixable: None,
        source_path: None,
    }
}

#[test]
fn accepts_a_matching_summary_without_adding_drift() {
    let local = local_rule_map();
    let meta = local.get("MD007").unwrap();
    let upstream = UpstreamRuleDocument {
        id: "MD007".into(),
        summary: meta.description.to_string(),
        name: String::new(),
        tags: Vec::new(),
        aliases: Vec::new(),
        properties: Vec::new(),
        examples: Vec::new(),
        fixable: None,
        source_path: None,
    };
    let mut items = Vec::new();
    compare_upstream_rule(&upstream, Some(meta), &mut items);
    assert!(items
        .iter()
        .all(|item| item.drift_type != DriftType::SummaryMismatch));
}
