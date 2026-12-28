use super::*;
use crate::{ConfigLoader, Locale};

#[test]
fn saved_settings_round_trip_and_resolve_the_nearest_source() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join(".markdownlint.json");
    let doc = temp.path().join("example.md");
    let mut config = MarkdownLintConfig::create_default_file(&path).unwrap();
    config.set_rule_enabled("MD013", false);
    config.set_rule_property("MD013", "line_length", json!(88));
    config.set_rule_property("MD013", "tables", json!(false));
    config.save(&path).unwrap();
    let actual = ConfigLoader::load_effective_config_with_source(&doc, None).unwrap();
    assert_eq!(actual.source.as_deref(), Some(path.as_path()));
    assert_eq!(actual.config, config);
    assert!(ConfigLoader::validate_effective_config(&doc, None)
        .unwrap()
        .is_empty());
    let absent = temp.path().join("missing/config.json");
    assert!(config.save(&absent).is_err());
    assert!(MarkdownLintConfig::create_default_file(&absent).is_err());
}

#[test]
fn invalid_roots_cannot_be_mutated_into_valid_configuration() {
    let mut config = MarkdownLintConfig { raw: json!([]) };
    config.set_rule_enabled("MD013", false);
    config.set_rule_property("MD013", "line_length", json!(1));
    let err = config.validate_cached_rules().remove(0);
    assert_eq!(err.kind_code(), "invalid_root");
    assert!(err.localized_message(Locale::Ja).contains("設定ルート"));
    assert_eq!((err.expected(), err.actual()), (None, None));
    assert!(err.allowed().is_empty());
    assert_eq!(
        json!(false),
        json!(
            MarkdownLintConfig {
                raw: json!({"default":false,"MD013":0})
            }
            .to_lint_options()
            .rules["MD013"]
                .enabled
        )
    );
}

#[test]
fn property_errors_carry_the_values_shown_in_diagnostics() {
    let config = MarkdownLintConfig {
        raw: json!({
            "MD013": {"bad_key": 20, "line_length":true, "tables":{}},
            "MD003":{"style":"not-a-style"}
        }),
    };
    let errors = config.validate_cached_rules();
    let lookup = |key: &str| {
        errors
            .iter()
            .find(|e| e.property.as_deref() == Some(key))
            .unwrap()
    };
    let bad = lookup("bad_key");
    assert_eq!(bad.kind_code(), "unknown_property");
    assert!(bad.localized_message(Locale::Ja).contains("MD013.bad_key"));
    for (prop, actual) in [("line_length", "boolean"), ("tables", "object")] {
        let err = lookup(prop);
        assert_eq!(err.kind_code(), "invalid_type");
        assert!(err.expected().is_some());
        assert_eq!(err.actual(), Some(actual));
    }
    let style = lookup("style");
    assert_eq!(style.kind_code(), "invalid_enum_value");
    assert_eq!(style.actual(), Some("not-a-style"));
    assert!(style.allowed().contains(&"atx"));
    assert!(style.localized_message(Locale::Ja).contains("MD003.style"));
}

#[test]
fn jsonc_and_line_counts_preserve_boundary_values() {
    let text = "{// note\r\"default\":false,}";
    assert_eq!(
        super::super::jsonc::parse_config_text(text).unwrap(),
        json!({"default":false})
    );
    assert!(super::super::jsonc::parse_config_text("{\"default\":false,  ").is_err());
    assert!(LineCounts::parse("lines_above", &json!([1, 2, 3, 4, 5, 6, 7])).is_some());
    assert!(LineCounts::parse("other", &json!(-1)).is_none());
}
