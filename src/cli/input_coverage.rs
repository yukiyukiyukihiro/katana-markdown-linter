use super::*;

#[test]
fn helper_filters_cover_extensions_reserved_names_and_invalid_globs() {
    assert!(is_markdown_file(Path::new("a.MARKDOWN")));
    assert!(!is_markdown_file(Path::new("a.txt")));
    assert!(is_reserved_directory_name("node_modules"));
    assert!(!is_reserved_directory_name("docs"));
    assert!(is_reserved_directory(Path::new("target")));
    assert!(!is_reserved_directory(Path::new("docs")));
    assert!(has_glob_chars("docs/*.md"));
    assert!(!has_glob_chars("docs/readme.md"));
    let mut paths = Vec::new();
    assert!(collect_input_path(&mut paths, "docs/readme.md").is_ok());
    assert_eq!(paths, vec![PathBuf::from("docs/readme.md")]);
    let mut paths = Vec::new();
    assert!(matches!(
        collect_glob_paths(&mut paths, "["),
        Err(InputExpandError::Glob(_))
    ));
}

#[test]
fn directory_and_pattern_failures_are_not_silent_empty_results() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing");
    let error = collect_markdown_files(&path, &mut vec![], false, false).unwrap_err();
    assert!(error.contains("missing"));

    let mut cli = Cli {
        include: vec!["*.md".into()],
        ..Cli::default()
    };
    let paths = vec![PathBuf::from("yes.md"), PathBuf::from("no.txt")];
    assert_eq!(
        filter_paths(paths, &cli, false).unwrap(),
        [PathBuf::from("yes.md")]
    );
    cli.exclude.push("[".into());
    assert!(matches!(
        filter_paths(vec![], &cli, true),
        Err(InputExpandError::Glob(_))
    ));
}
