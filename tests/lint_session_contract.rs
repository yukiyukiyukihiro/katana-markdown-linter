use katana_markdown_linter::{LintOptions, LintSession, MarkdownLinter, RuleConfig, Severity};
use std::collections::HashMap;

fn options(rule: &str) -> LintOptions {
    let mut rules = HashMap::new();
    rules.insert(
        rule.to_string(),
        RuleConfig {
            enabled: true,
            properties: HashMap::new(),
        },
    );
    LintOptions {
        rules,
        default_severity: Severity::Warning,
    }
}

#[test]
fn new_session_and_same_input_match_full_lint() {
    let text = "#Heading\n";
    let config = options("MD018");
    let session = LintSession::default();
    assert_eq!(
        session.lint(text, &config).unwrap(),
        MarkdownLinter::lint(text, &config).unwrap()
    );
    assert_eq!(
        session.lint(text, &config).unwrap(),
        session.lint(text, &config).unwrap()
    );
}

#[test]
fn one_line_change_is_rechecked() {
    let config = options("MD018");
    let session = LintSession::default();
    let bad = session.lint("#Heading\n", &config).unwrap();
    let good = session.lint("# Heading\n", &config).unwrap();
    assert!(!bad.is_empty());
    assert!(!good.iter().any(|d| d.rule_id == "MD018"));
    assert_eq!(good, MarkdownLinter::lint("# Heading\n", &config).unwrap());
}

#[test]
fn configuration_change_is_not_a_cache_hit() {
    let text = "#Heading\n";
    let session = LintSession::default();
    let enabled = options("MD018");
    let mut disabled = enabled.clone();
    disabled.rules.get_mut("MD018").unwrap().enabled = false;
    assert!(!session.lint(text, &enabled).unwrap().is_empty());
    assert_eq!(
        session.lint(text, &disabled).unwrap(),
        MarkdownLinter::lint(text, &disabled).unwrap()
    );
}

#[test]
fn mutating_returned_results_does_not_corrupt_the_cached_value() {
    let config = options("MD018");
    let session = LintSession::default();
    let mut first = session.lint("#Heading\n", &config).unwrap();
    first.clear();
    let second = session.lint("#Heading\n", &config).unwrap();
    assert_eq!(second, MarkdownLinter::lint("#Heading\n", &config).unwrap());
    assert!(!second.is_empty());
}

#[test]
fn cloned_sessions_are_safe_for_parallel_use() {
    let config = options("MD018");
    let session = LintSession::default();
    let expected = MarkdownLinter::lint("#Heading\n", &config).unwrap();
    const WORKERS: usize = 8;
    let threads = (0..WORKERS)
        .map(|_| {
            let worker = session.clone();
            let config = config.clone();
            std::thread::spawn(move || worker.lint("#Heading\n", &config).unwrap())
        })
        .collect::<Vec<_>>();
    for thread in threads {
        assert_eq!(thread.join().unwrap(), expected);
    }
}
