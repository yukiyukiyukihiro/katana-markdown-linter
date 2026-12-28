use super::*;

#[test]
fn identical_queries_reuse_results_without_exposing_content() {
    let opts = LintOptions::default();
    let cache = LintSession::default();
    let a = Path::new("one.md");
    let b = Path::new("two.md");
    let text = "#private";
    cache.check(a, text, &opts).unwrap();
    let first = cache.state.lock().unwrap().entries[0].clone();
    cache.check(a, text, &opts).unwrap();
    assert!(Arc::ptr_eq(&first, &cache.state.lock().unwrap().entries[0]));
    assert!(!format!("{cache:?}").contains(text));
    assert!(cache.lookup(first.hash, b, text, &opts).is_none());
    assert!(cache.lookup(first.hash, a, "#changed", &opts).is_none());
    cache.forget(a);
    assert!(cache.lookup(first.hash, a, text, &opts).is_none());
    assert_eq!(cache.state.lock().unwrap().bytes, 0);
}

#[test]
fn hit_refreshes_recency_and_eviction_is_bounded() {
    let opts = LintOptions::default();
    let cache = LintSession::default();
    for i in 0..MAX_ENTRIES {
        cache.lint(&format!("line {i}"), &opts).unwrap();
    }
    cache.lint("line 0", &opts).unwrap();
    cache.lint("one extra", &opts).unwrap();
    let state = cache.state.lock().unwrap();
    assert_eq!(state.entries.len(), MAX_ENTRIES);
    assert!(state.entries.iter().any(|e| e.text == "line 0"));
    assert!(!state.entries.iter().any(|e| e.text == "line 1"));
    assert!(state.bytes <= MAX_BYTES);
}

#[test]
fn rule_changes_never_use_stale_successes() {
    let mut opts = LintOptions::default();
    let cache = LintSession::default();
    let input = "#Title\n";
    let old = cache.lint(input, &opts).unwrap();
    assert!(old.iter().any(|d| d.rule_id == "MD018"));
    opts.rules.insert("MD018".into(), Default::default());
    let new = cache.lint(input, &opts).unwrap();
    assert!(!new.iter().any(|d| d.rule_id == "MD018"));
    assert_eq!(new, MarkdownLinter::lint(input, &opts).unwrap());
}

#[test]
fn invalid_properties_are_never_cached() {
    let cache = LintSession::default();
    let mut opts = LintOptions::default();
    let rule = opts.rules.entry("MD060".into()).or_default();
    rule.enabled = true;
    rule.properties.insert("style".into(), "invalid".into());
    assert!(cache.lint("| h |\n|---|\n", &opts).is_err());
    assert!(cache.state.lock().unwrap().entries.is_empty());
}

#[test]
fn oversized_entries_bypass_storage() {
    let cache = LintSession::default();
    let mut opts = LintOptions::default();
    let rule = opts.rules.entry("MD018".into()).or_default();
    rule.properties
        .insert("unused".into(), "a".repeat(MAX_BYTES));
    cache.lint("#Heading", &opts).unwrap();
    assert_eq!(cache.state.lock().unwrap().bytes, 0);
}

#[test]
fn parallel_inserts_share_one_entry() {
    let cache = LintSession::default();
    let opts = LintOptions::default();
    let create = || Entry {
        hash: cache.hasher.hash_one("document"),
        scope: PathBuf::from("doc.md"),
        text: "document".into(),
        options: opts.clone(),
        results: Vec::new(),
        weight: 1,
    };
    cache.remember(create());
    cache.remember(create());
    let state = cache.state.lock().unwrap();
    assert_eq!(state.entries.len(), 1);
    assert_eq!(state.bytes, 1);
}

#[test]
fn oversized_text_bypasses_cache_but_still_validates_options() {
    let cache = LintSession::default();
    let mut opts = LintOptions::default();
    let rule = opts.rules.entry("MD060".into()).or_default();
    rule.enabled = true;
    rule.properties.insert("style".into(), "invalid".into());
    let oversized = "a".repeat(MAX_BYTES + 1);
    let error = cache.lint(&oversized, &opts).unwrap_err();
    assert_eq!(
        error.to_string(),
        MarkdownLinter::lint(&oversized, &opts)
            .unwrap_err()
            .to_string()
    );
    assert!(cache.state.lock().unwrap().entries.is_empty());
}

#[test]
fn closing_a_document_preserves_the_other_documents_and_their_byte_budget() {
    let session = LintSession::default();
    let options = LintOptions::default();
    for path in ["one.md", "two.md"] {
        session.check(Path::new(path), "#Same\n", &options).unwrap();
    }
    session.forget(Path::new("one.md"));
    let state = session.state.lock().unwrap();
    assert_eq!(state.entries.len(), 1);
    assert_eq!(state.entries[0].scope, Path::new("two.md"));
    assert_eq!(state.bytes, state.entries[0].weight);
}
