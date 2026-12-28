use super::parse;

#[test]
fn parses_rule_document_parameters() {
    let document = parse::parse_rule_document(
        r#"# `MD060` - Table column style

Tags: `table`

Aliases: `table-column-style`

Parameters:

- `aligned_delimiter`: Aligned delimiter columns (`boolean`, default `false`)
- `style`: Table column style (`string`, default `any`, values `aligned` /
  `any` / `compact` / `tight`)
"#,
    )
    .expect("document should parse");

    assert_eq!(document.id, "MD060");
    assert_eq!(document.name, "table-column-style");
    assert_eq!(document.tags, vec!["table"]);
    assert_eq!(document.properties.len(), 2);
    assert_eq!(
        document.properties[1].values,
        vec!["aligned", "any", "compact", "tight"]
    );
}
#[test]
fn parses_rule_document_fenced_examples() {
    let document = parse::parse_rule_document(
        r#"# `MD999` - Example rule

Tags: `test`

Aliases: `example-rule`

This is not a fixture.

```markdown
# Heading

text
```

```json
{ "MD999": false }
```
"#,
    )
    .expect("document should parse");

    assert_eq!(document.examples.len(), 2);
    assert_eq!(document.examples[0].language.as_deref(), Some("markdown"));
    assert_eq!(document.examples[0].content, "# Heading\n\ntext");
    assert_eq!(document.examples[1].language.as_deref(), Some("json"));
}

#[test]
fn tags_inside_parameters_preserve_adapter_behavior() {
    let source = "# `MD999` - Example\nParameters:\n- `one`: First (`boolean`)\nTags: `test`\n- `two`: Second (`number`)\n";
    let runtime = super::UpstreamDocumentService::parse_rule_document(source).unwrap();
    let build = super::common::parse_document(source, None, |property, _| property).unwrap();
    assert_eq!(runtime.tags, ["test"]);
    assert_eq!(runtime.properties.len(), 2);
    assert_eq!(build.properties.len(), 1);
}

#[test]
fn catalog_distinguishes_non_rules_from_broken_rule_documents() {
    use super::UpstreamDocumentService;
    use std::fs;

    let dir = tempfile::tempdir().unwrap();
    let docs = dir.path();
    fs::write(docs.join("CustomRules.md"), "not a rule").unwrap();
    fs::write(docs.join("md001.md"), "# `MD001` - Title\n").unwrap();
    let catalog = UpstreamDocumentService::load_catalog_from_dir(docs).unwrap();
    assert_eq!(catalog.rules.len(), 1);
    assert_eq!(catalog.rules[0].id, "MD001");
    fs::write(docs.join("md002.md"), "invalid markdown header").unwrap();
    let error = UpstreamDocumentService::load_catalog_from_dir(docs).unwrap_err();
    assert!(error.contains("md002.md") && error.contains("invalid rule header"));
    let missing = UpstreamDocumentService::load_catalog_from_dir(&docs.join("absent")).unwrap_err();
    assert!(missing.contains("absent"));
}

#[test]
fn rejects_invalid_documents_and_reads_localized_docs() {
    assert!(parse::parse_rule_document("").is_err());
    assert!(parse::parse_rule_document("not a heading").is_err());
    assert!(parse::parse_rule_document("# `MD001` title").is_err());

    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("ja")).unwrap();
    std::fs::write(dir.path().join("md001.md"), "English").unwrap();
    std::fs::write(dir.path().join("ja/md001.md"), "日本語").unwrap();
    for (locale, expected) in [
        (crate::Locale::En, "English"),
        (crate::Locale::Ja, "日本語"),
    ] {
        let text = super::super::UpstreamDocumentService::get_rule_documentation_from_dir(
            "MD001",
            locale,
            dir.path(),
        )
        .unwrap();
        assert_eq!(text, expected);
    }
    let error = super::super::UpstreamDocumentService::get_rule_documentation_from_dir(
        "MD999",
        crate::Locale::En,
        dir.path(),
    )
    .unwrap_err();
    assert!(error.contains("MD999") && error.contains("failed to read documentation"));
}

#[test]
fn parses_parameter_fallbacks_and_ignores_orphan_continuations() {
    let document = parse::parse_rule_document(
        "# `MD999` - Example\n\nParameters:\n  orphan continuation\n- `unknown`: No type\n- `mystery`: Value (custom, default `quoted`)\n- `number`: Number (`number`, default `1`)\n- `array`: Array (`string[]`, values a / b)\n",
    )
    .unwrap();
    assert_eq!(document.properties[0].value_type, "unknown");
    assert_eq!(document.properties[1].value_type, "custom");
    assert_eq!(
        document.properties[1].default_value.as_deref(),
        Some("quoted")
    );
    assert_eq!(document.properties[2].value_type, "integer");
    assert_eq!(document.properties[3].value_type, "array");
    assert_eq!(document.properties[3].values, ["a", "b)"]);
}

#[test]
fn document_service_exposes_default_documentation_error() {
    let error =
        super::super::UpstreamDocumentService::get_rule_documentation("MD999", crate::Locale::En)
            .unwrap_err();
    assert!(error.contains("failed to read documentation"));
}

#[cfg(unix)]
#[test]
fn document_helpers_reject_non_utf8_and_unclosed_tokens() {
    use std::os::unix::ffi::OsStrExt;
    assert!(!super::catalog::is_rule_doc(std::path::Path::new(
        std::ffi::OsStr::from_bytes(b"\xff.md"),
    )));
    assert!(super::tokens::parse_backtick_list("`unclosed").is_empty());
}

#[test]
fn catalog_reports_the_path_of_unreadable_utf8_documents() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("md001.md"), [0xff]).unwrap();
    let error = super::UpstreamDocumentService::load_catalog_from_dir(dir.path()).unwrap_err();
    assert!(error.contains("md001.md"), "{error}");
}
