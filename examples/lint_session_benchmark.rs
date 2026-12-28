use katana_markdown_linter::{LintOptions, LintResult, LintSession, MarkdownLinter};
use std::time::Instant;

const DOCUMENTS: usize = 64;
const ROUNDS: usize = 7;

fn measure(
    inputs: &[String],
    expected: &[Vec<LintResult>],
    check: impl Fn(&str) -> Vec<LintResult>,
) -> u128 {
    let start = Instant::now();
    let results: Vec<_> = inputs.iter().map(|text| check(text)).collect();
    let elapsed = start.elapsed().as_micros();
    assert_eq!(results, expected);
    elapsed
}

fn main() {
    let options = LintOptions::default();
    let check = |text: &str| MarkdownLinter::lint(text, &options).unwrap();
    let documents: Vec<_> = (0..DOCUMENTS)
        .map(|i| format!("#Heading {i}\n\nText\n"))
        .collect();
    let mut edited = documents.clone();
    edited[0] = "# Heading 0\n\nText\n".into();
    let baseline: Vec<_> = documents.iter().map(|s| check(s)).collect();
    let changed: Vec<_> = edited.iter().map(|s| check(s)).collect();
    for round in 0..ROUNDS {
        let session = LintSession::default();
        let cached = |s: &str| session.lint(s, &options).unwrap();
        let first = || measure(&documents, &baseline, check);
        let second = || measure(&documents, &baseline, cached);
        let (direct, cold) = if round % 2 == 0 {
            (first(), second())
        } else {
            let fresh = second();
            (first(), fresh)
        };
        let repeat = second();
        let one = measure(&edited, &changed, cached);
        let full = measure(&edited, &changed, check);
        println!("round={round} files={DOCUMENTS} us direct={direct} cold={cold} repeat={repeat} one={one} changed_full={full}");
    }
}
