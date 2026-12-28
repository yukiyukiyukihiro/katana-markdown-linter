use super::*;
use std::path::Path;

#[test]
fn rejects_empty_absolute_directory_and_nul_paths() {
    assert!(clean_relative_path("").is_err());
    assert!(clean_relative_path("/tmp/file.md").is_err());
    assert!(clean_relative_path(".").is_ok());
    let directory = tempfile::tempdir().unwrap();
    assert!(read_markdown_file(directory.path()).is_err());
    assert!(read_markdown_file(Path::new("bad\0.md")).is_err());
}

#[test]
fn invalid_path_inspection_is_not_equivalent_to_a_missing_file() {
    assert!(super::is_symlink(Path::new("bad\0name"))
        .unwrap_err()
        .contains("cannot inspect"));
}
