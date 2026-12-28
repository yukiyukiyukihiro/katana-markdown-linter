use super::*;
use std::path::Path;

#[test]
fn missing_directory_returns_walk_error() {
    let result = collect_markdown_files(Path::new("/definitely/missing/kml-mcp"), false);
    assert!(result.is_err());
}

#[test]
fn markdown_extension_matching_is_case_insensitive() {
    assert!(is_markdown_file(Path::new("doc.MD")));
    assert!(is_markdown_file(Path::new("doc.markdown")));
    assert!(!is_markdown_file(Path::new("doc.txt")));
}
