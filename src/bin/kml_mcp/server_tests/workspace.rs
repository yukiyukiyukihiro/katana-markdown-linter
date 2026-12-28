use super::*;

const INVALID_UTF8_PREFIX: [u8; 2] = [0xff, 0xfe];

#[tokio::test]
async fn file_tools_check_and_preview_inside_workspace() {
    let workspace = workspace_with_bad_heading("mcp-file-preview");
    let server = server_for_workspace(workspace.path());

    let Json(check) = server
        .check_file(Parameters(FileRequest {
            path: "bad.md".to_string(),
            config_path: None,
            locale: Some("en".to_string()),
        }))
        .await
        .expect("check_file should succeed");
    assert_eq!(check.path, "bad.md");
    assert!(check.issue_count > 0);

    let Json(preview) = server
        .fix_file_preview(Parameters(FileRequest {
            path: "bad.md".to_string(),
            config_path: None,
            locale: None,
        }))
        .await
        .expect("preview should succeed");
    assert!(preview.changed);
    assert!(preview.diff.contains("-#Title"));
    assert!(preview.diff.contains("+# Title"));
    assert_eq!(
        std::fs::read_to_string(workspace.path().join("bad.md")).unwrap(),
        "#Title\n"
    );
}

#[tokio::test]
async fn apply_requires_opt_in_and_updates_workspace_file() {
    let workspace = workspace_with_bad_heading("mcp-file-apply");
    let server = server_for_workspace(workspace.path());
    let request = |apply| {
        Parameters(FixFileApplyRequest {
            path: "bad.md".to_string(),
            config_path: None,
            locale: None,
            apply,
        })
    };

    let err = server
        .fix_file_apply(request(false))
        .await
        .err()
        .expect("apply flag should be required");
    assert!(err.contains("apply: true"));

    let Json(apply) = server
        .fix_file_apply(request(true))
        .await
        .expect("apply should succeed");
    assert!(apply.changed);
    assert_eq!(
        std::fs::read_to_string(workspace.path().join("bad.md")).unwrap(),
        "# Title\n"
    );
}

#[tokio::test]
async fn check_directory_respects_gitignore() {
    let workspace = temp_workspace("mcp-directory");
    write_file(workspace.path(), ".gitignore", "ignored.md\n");
    write_file(workspace.path(), "kept.md", "#Title\n");
    write_file(workspace.path(), "ignored.md", "#Title\n");
    let server = server_for_workspace(workspace.path());

    let Json(response) = server
        .check_directory(Parameters(DirectoryRequest {
            path: ".".to_string(),
            config_path: None,
            locale: None,
            respect_gitignore: Some(true),
        }))
        .await
        .expect("check_directory should succeed");
    let paths = response
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect::<Vec<_>>();
    assert!(paths.contains(&"kept.md"));
    assert!(!paths.contains(&"ignored.md"));
}

#[tokio::test]
async fn workspace_policy_rejects_parent_paths() {
    let workspace = temp_workspace("mcp-path-policy");
    write_file(workspace.path(), "bad.md", "#Title\n");
    let server = server_for_workspace(workspace.path());

    let parent = workspace_path_error(&server, "../bad.md").await;
    assert!(parent.contains("inside the workspace root"));
}

#[cfg(unix)]
#[tokio::test]
async fn workspace_policy_rejects_symbolic_paths() {
    let workspace = temp_workspace("mcp-symlink-policy");
    write_file(workspace.path(), "bad.md", "#Title\n");
    let server = server_for_workspace(workspace.path());
    std::os::unix::fs::symlink(
        workspace.path().join("bad.md"),
        workspace.path().join("link.md"),
    )
    .expect("symlink should be created");
    let error = workspace_path_error(&server, "link.md").await;
    assert!(error.contains("Symbolic") || error.contains("symbolic"));
}

async fn workspace_path_error(server: &KmlMcpServer, path: &str) -> String {
    server
        .check_file(Parameters(FileRequest {
            path: path.to_string(),
            config_path: None,
            locale: None,
        }))
        .await
        .err()
        .expect("workspace path must be rejected")
}

#[tokio::test]
async fn check_file_reports_non_utf8_file_as_error() {
    let workspace = temp_workspace("mcp-non-utf8");
    std::fs::write(workspace.path().join("binary.md"), INVALID_UTF8_PREFIX)
        .expect("binary fixture should be written");
    let server = server_for_workspace(workspace.path());

    let message = server
        .check_file(Parameters(FileRequest {
            path: "binary.md".to_string(),
            config_path: None,
            locale: None,
        }))
        .await
        .err()
        .expect("non UTF-8 Markdown should fail");

    assert!(
        message.starts_with("file is not UTF-8 or could not be read:"),
        "{message}"
    );
}

fn workspace_with_bad_heading(name: &str) -> TempDir {
    let workspace = temp_workspace(name);
    write_file(workspace.path(), "bad.md", "#Title\n");
    write_file(
        workspace.path(),
        ".markdownlint.json",
        "{ \"default\": true }\n",
    );
    workspace
}

#[tokio::test]
async fn directory_results_keep_valid_files_and_identify_invalid_utf8() {
    let dir = workspace_with_bad_heading("mixed");
    std::fs::write(dir.path().join("invalid.md"), INVALID_UTF8_PREFIX).unwrap();
    let server = server_for_workspace(dir.path());
    let Json(report) = server
        .check_directory(Parameters(DirectoryRequest {
            path: ".".into(),
            config_path: None,
            locale: None,
            respect_gitignore: Some(false),
        }))
        .await
        .unwrap();
    assert_eq!(report.files.len(), 1);
    assert_eq!(report.files[0].path, "bad.md");
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].path, "invalid.md");
    assert!(report.errors[0].message.contains("UTF-8"));
}
