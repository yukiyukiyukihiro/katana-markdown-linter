#[path = "support/workspace.rs"]
mod workspace;

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use workspace::TestDir;

fn run(paths: &[PathBuf], args: &[&str], expected: i32) -> Value {
    let result = Command::new(env!("CARGO_BIN_EXE_kml"))
        .args(["check", "--output", "json"])
        .args(args)
        .args(paths)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(expected), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn fixture(root: &Path) -> Vec<PathBuf> {
    let child = root.join("nested");
    fs::create_dir(&child).unwrap();
    fs::write(
        root.join(".markdownlint.json"),
        r#"{"default": false, "MD018": true}"#,
    )
    .unwrap();
    fs::write(
        child.join(".markdownlint.json"),
        r#"{"default": false, "MD009": true}"#,
    )
    .unwrap();
    let mut files = Vec::new();
    for i in 0..80 {
        let dir = if i % 2 == 0 { root } else { &child };
        let path = dir.join(format!("{i:02}.md"));
        fs::write(&path, "#Title\n\nTrailing \n").unwrap();
        files.push(path);
    }
    files.sort();
    files
}

#[test]
fn mixed_directories_use_individual_configs_and_stable_sorted_results() {
    let dir = TestDir::new("batch-config");
    let files = fixture(dir.path());
    let input = [dir.path().to_owned(), files[0].clone()];
    let report = run(&input, &[], 1);
    assert_eq!(report["summary"]["total_files"], files.len());
    assert_eq!(report["summary"]["total_issues"], files.len());
    assert_eq!(run(&input, &[], 1), report);
    for (path, file) in files.iter().zip(report["files"].as_array().unwrap()) {
        let id = if path.parent() == Some(dir.path()) {
            "MD018"
        } else {
            "MD009"
        };
        assert_eq!(file["path"], path.to_str().unwrap());
        assert_eq!(file["diagnostics"][0]["rule_id"], id);
        assert_eq!(fs::read_to_string(path).unwrap(), "#Title\n\nTrailing \n");
    }
    let config = dir.path().join(".markdownlint.json");
    let explicit = run(&input, &["--config", config.to_str().unwrap()], 1);
    assert!(explicit["files"]
        .as_array()
        .unwrap()
        .iter()
        .all(|file| file["diagnostics"][0]["rule_id"] == "MD018"));
}

#[test]
fn read_errors_stay_in_path_order_with_other_files_present() {
    let dir = TestDir::new("batch-errors");
    let mut files = fixture(dir.path());
    let missing = [0, 22, 49, 79].map(|i| files[i].clone());
    for path in &missing {
        fs::remove_file(path).unwrap();
    }
    files.reverse();
    let report = run(&files, &[], 2);
    assert_eq!(
        report["summary"]["total_files"],
        files.len() - missing.len()
    );
    let errors = report["errors"].as_array().unwrap();
    assert_eq!(errors.len(), missing.len());
    for (error, path) in errors.iter().zip(missing) {
        assert_eq!(error["kind"], "filesystem");
        assert_eq!(error["path"], path.to_str().unwrap());
    }
}

#[test]
fn invalid_nested_config_blocks_every_write_in_a_large_batch() {
    let dir = TestDir::new("batch-invalid");
    let files = fixture(dir.path());
    fs::write(
        dir.path().join("nested/.markdownlint.json"),
        r#"{"MD999": true}"#,
    )
    .unwrap();
    let report = run(&files, &["--fix"], 2);
    assert_eq!(report["errors"].as_array().unwrap().len(), 1);
    assert!(report["files"].as_array().unwrap().is_empty());
    for path in files {
        assert_eq!(fs::read_to_string(path).unwrap(), "#Title\n\nTrailing \n");
    }
}

#[cfg(unix)]
#[test]
fn walker_keeps_markdown_file_symlinks_and_ignores_broken_links_and_directories() {
    use std::os::unix::fs::symlink;
    let dir = TestDir::new("batch-symlinks");
    let root = dir.path();
    fs::write(root.join("source.txt"), "# Clean\n").unwrap();
    symlink(root.join("source.txt"), root.join("file.MARKDOWN")).unwrap();
    symlink(root.join("absent.txt"), root.join("broken.md")).unwrap();
    fs::create_dir(root.join("dir.md")).unwrap();
    let report = run(&[root.to_owned()], &[], 0);
    assert_eq!(report["summary"]["total_files"], 1);
    assert_eq!(
        report["files"][0]["path"],
        root.join("file.MARKDOWN").to_str().unwrap()
    );
}
