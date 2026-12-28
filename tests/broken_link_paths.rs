use katana_markdown_linter::rules::markdown::{BrokenLinkRule, MarkdownRule};
use std::path::Path;

#[test]
fn encoded_local_path_with_query_is_checked_after_decoding() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("release notes.md"), "").expect("target should be created");
    let source = root.join("doc.md");
    let diagnostics = BrokenLinkRule.evaluate(
        &source,
        "[Present](release%20notes.md?view=full#details)\n[Missing](missing%20file.md?view=full)\n",
    );

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].message,
        "Broken local link: missing%20file.md?view=full"
    );
}

#[test]
fn literal_plus_and_malformed_percent_keep_existing_path_behavior() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("c++ guide.md"), "").expect("target should be created");
    std::fs::write(root.join("bad%ZZ.md"), "").expect("target should be created");
    let source = root.join("doc.md");
    let diagnostics = BrokenLinkRule.evaluate(
        &source,
        "[Plus](c++%20guide.md)\n[Malformed](bad%ZZ.md)\n[Missing](bad%2.md)\n",
    );

    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].message, "Broken local link: bad%2.md");
}

#[test]
fn external_urls_and_fragments_remain_ignored() {
    let source = Path::new("/tmp/katana-markdown-linter-broken-link-paths-doc.md");
    let content = "[Web](https://example.com/release%20notes.md?x=1)\n[Fragment](#section)\n";

    assert!(BrokenLinkRule.evaluate(source, content).is_empty());
}

#[test]
fn encoded_paths_decode_once_and_preserve_the_original_diagnostic_span() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["案内#巻.md", "%20.md", "invalid%FF.md"] {
        std::fs::write(dir.path().join(name), "").unwrap();
    }
    let source = dir.path().join("index.md");
    let content = concat!(
        "[A](%E6%A1%88%E5%86%85%23%E5%B7%BB.md?v=1#anchor)\n",
        "[B](%2520.md) [C](invalid%FF.md) [D](?version=1)\n",
        "[E](%2Fnot-relative.md)\n",
        "[F](no%20file.md?#a)\n",
    );
    let issues = BrokenLinkRule.evaluate(&source, content);
    assert_eq!(issues.len(), 1);
    assert_eq!(issues[0].range.start_line, 4);
    let range = &issues[0].range;
    let text = content.lines().nth(range.start_line - 1).unwrap();
    assert_eq!(
        &text[range.start_column - 1..range.end_column - 1],
        "no%20file.md?#a"
    );
}
