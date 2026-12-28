use super::*;
use tempfile::TempDir;

fn workspace() -> TempDir {
    tempfile::Builder::new()
        .prefix("kml-workspace")
        .tempdir()
        .unwrap()
}

#[test]
fn missing_root_and_paths_are_reported() {
    let root = workspace();
    let ws = Workspace::new(root.path().to_path_buf()).unwrap();
    assert!(ws.resolve_existing("missing.md").is_err());
    std::fs::create_dir(root.path().join("dir")).unwrap();
    assert!(ws
        .lint_directory("dir", None, false)
        .unwrap()
        .files
        .is_empty());
    assert!(ws.lint_directory("missing", None, false).is_err());
}

#[test]
fn explicit_config_and_apply_fix_write_the_expected_content() {
    let root = workspace();
    std::fs::write(
        root.path().join(".markdownlint.json"),
        "{\"default\":true}\n",
    )
    .unwrap();
    std::fs::write(root.path().join("bad.md"), "#Title\n").unwrap();
    let ws = Workspace::new(root.path().to_path_buf()).unwrap();
    let lint = ws.lint_file("bad.md", Some(".markdownlint.json")).unwrap();
    assert!(!lint.diagnostics.is_empty());
    let fixed = ws.apply_fix("bad.md", Some(".markdownlint.json")).unwrap();
    assert!(fixed.changed);
    assert_eq!(
        std::fs::read_to_string(root.path().join("bad.md")).unwrap(),
        "# Title\n"
    );
}

#[test]
fn files_and_missing_directories_are_not_workspace_roots() {
    let dir = workspace();
    let file = dir.path().join("file.md");
    assert!(Workspace::new(file.clone()).is_err());
    std::fs::write(&file, "# Title\n").unwrap();
    let ws = Workspace::new(dir.path().into()).unwrap();
    assert!(ws.lint_directory("file.md", None, false).is_err());
    assert!(!ws.apply_fix("file.md", None).unwrap().changed);
    std::fs::write(dir.path().join("bad.json"), "{").unwrap();
    assert!(ws.lint_file("file.md", Some("bad.json")).is_err());
}

#[test]
fn apply_preserves_the_write_error_if_the_target_becomes_a_directory() {
    let root = workspace();
    let file = root.path().join("note.md");
    std::fs::write(&file, "#Title\n").unwrap();
    let ws = Workspace::new(root.path().into()).unwrap();
    let preview = ws.preview_fix("note.md", None).unwrap();
    assert!(preview.changed);
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    let err = Workspace::write_preview(preview).unwrap_err();
    assert!(err.contains("failed to write fixed file"));
    assert!(file.is_dir());
}

#[test]
fn failed_previews_and_applies_preserve_the_original_bytes() {
    let root = workspace();
    let ws = Workspace::new(root.path().into()).unwrap();
    let path = root.path().join("note.md");
    assert!(ws.apply_fix("note.md", None).is_err());
    assert!(!path.exists());
    std::fs::write(&path, [0xff]).unwrap();
    let err = ws.apply_fix("note.md", None).unwrap_err();
    assert!(err.contains("not UTF-8"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), [0xff]);
    std::fs::write(&path, "#Title\n").unwrap();
    std::fs::write(root.path().join("bad.json"), "{").unwrap();
    for name in ["missing.json", "bad.json"] {
        let error = ws.preview_fix("note.md", Some(name)).unwrap_err();
        assert_eq!(ws.apply_fix("note.md", Some(name)).unwrap_err(), error);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "#Title\n");
    }
}

#[cfg(unix)]
#[test]
fn a_symlinked_default_config_blocks_workspace_edits() {
    let root = workspace();
    let ws = Workspace::new(root.path().into()).unwrap();
    std::fs::write(root.path().join("note.md"), "#Title\n").unwrap();
    std::os::unix::fs::symlink("missing", root.path().join(".markdownlint.json")).unwrap();
    assert!(ws
        .apply_fix("note.md", None)
        .unwrap_err()
        .contains("symbolic paths are not allowed"));
    assert_eq!(
        std::fs::read_to_string(root.path().join("note.md")).unwrap(),
        "#Title\n"
    );
}
